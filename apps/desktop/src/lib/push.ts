// Web Push client for call-ring notifications (hosted PWA only).
//
// Contract:
//   GET    /v1/push/config            → { enabled, public_key }
//   POST   /v1/push/subscriptions     → subscription.toJSON()
//   DELETE /v1/push/subscriptions     → { endpoint }
//
// Constraints:
// - Browser web builds only: never Tauri, never Vite dev, secure context required.
// - No web storage APIs; module state is in memory only.
// - Notification.requestPermission() only runs from an explicit user action.
// - iOS web push requires the installed Home Screen app; we expose
//   isIosNonStandalone() so UI can guide Safari users before they try.
// - Logout detaches this browser endpoint server-side but keeps the browser
//   PushManager subscription + permission so the next signed-in account can
//   re-sync silently without a new permission prompt.

import { useCallback, useEffect, useSyncExternalStore, useState } from 'react';
import { ApiError, apiRequest } from './api';
import { isStandaloneDisplay } from './pwa';
import { isTauriRuntime } from './secure-store';
import { formatRetryAfter, isOffline, rateLimitMessage } from '../features/auth/error-copy';
import { authedRequest } from '../features/auth/session';

export type CallPushStatus =
  | 'unsupported'
  | 'disabled'
  | 'needs_install'
  | 'denied'
  | 'default'
  | 'subscribed'
  | 'unsubscribed';

export type CallPushUiStatus = CallPushStatus | 'loading';

export type PushErrorReason =
  | 'unsupported'
  | 'needs_install'
  | 'disabled'
  | 'permission-denied'
  | 'subscription-failed';

export class PushError extends Error {
  readonly reason: PushErrorReason;

  constructor(reason: PushErrorReason, message: string) {
    super(message);
    this.name = 'PushError';
    this.reason = reason;
  }
}

export type PushToast = (tone: 'info' | 'success' | 'error', message: string) => void;

interface PushConfig {
  enabled: boolean;
  public_key: string | null;
}

const STATUS_COPY: Record<CallPushStatus, string> = {
  unsupported: 'Not available on this browser.',
  disabled: "Call notifications aren't available right now.",
  needs_install: 'Add Vimto to your Home Screen first to enable call notifications on iPhone.',
  denied: 'Notifications are blocked in your browser settings.',
  default: 'Get a notification when someone calls while Vimto is closed or in the background.',
  unsubscribed: 'Get a notification when someone calls while Vimto is closed or in the background.',
  subscribed: 'On for this device.',
};

/** Quiet Modern Cordial copy for each call-notification state. */
export function callPushStatusCopy(status: CallPushUiStatus): string {
  if (status === 'loading') return 'Checking call notifications…';
  return STATUS_COPY[status];
}

export function isIosDevice(): boolean {
  if (typeof navigator === 'undefined') return false;
  const ua = navigator.userAgent || '';
  return /iP(hone|ad|od)/.test(ua) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
}

/** True on iPhone/iPad Safari/browser tabs where Web Push needs Home Screen install. */
export function isIosNonStandalone(): boolean {
  return isIosDevice() && !isStandaloneDisplay();
}

function pushBaseReady(): boolean {
  if (typeof window === 'undefined' || typeof navigator === 'undefined') return false;
  if (isTauriRuntime()) return false;
  if (!import.meta.env.PROD) return false;
  return window.isSecureContext === true;
}

function pushApisPresent(): boolean {
  return (
    typeof window !== 'undefined' &&
    typeof navigator !== 'undefined' &&
    'serviceWorker' in navigator &&
    'PushManager' in window &&
    'Notification' in window
  );
}

/** Feature detect for actionable Web Push (excludes iOS non-standalone guidance). */
export function isWebPushSupported(): boolean {
  return pushBaseReady() && !isIosNonStandalone() && pushApisPresent();
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

let cachedConfig: PushConfig | null = null;

function parsePushConfig(payload: unknown): PushConfig | null {
  if (!isRecord(payload)) return null;
  const { enabled, public_key } = payload;
  if (typeof enabled !== 'boolean') return null;
  if (public_key !== null && typeof public_key !== 'string') return null;
  return { enabled, public_key };
}

async function requestPushConfig(): Promise<PushConfig> {
  const payload = await authedRequest<unknown>('/v1/push/config');
  const parsed = parsePushConfig(payload);
  if (!parsed) {
    throw new PushError('disabled', STATUS_COPY.disabled);
  }
  cachedConfig = parsed;
  return parsed;
}

async function configForStatus(): Promise<PushConfig> {
  try {
    return await requestPushConfig();
  } catch (error) {
    console.debug('[vimto] push config unavailable', error);
    return { enabled: false, public_key: null };
  }
}

export function urlBase64ToUint8Array(base64String: string): Uint8Array<ArrayBuffer> {
  const padding = '='.repeat((4 - (base64String.length % 4)) % 4);
  const base64 = (base64String + padding).replace(/-/g, '+').replace(/_/g, '/');
  const rawData = atob(base64);
  const output = new Uint8Array(rawData.length);
  for (let index = 0; index < rawData.length; index += 1) {
    output[index] = rawData.charCodeAt(index);
  }
  return output;
}

function notificationPermission(): NotificationPermission | 'denied' {
  if (typeof Notification === 'undefined') return 'denied';
  try {
    return Notification.permission;
  } catch {
    return 'denied';
  }
}

function waitForReadyRegistration(timeoutMs = 6000): Promise<ServiceWorkerRegistration | null> {
  if (typeof window === 'undefined' || typeof navigator === 'undefined' || !('serviceWorker' in navigator)) {
    return Promise.resolve(null);
  }
  return new Promise((resolve) => {
    let settled = false;
    const finish = (registration: ServiceWorkerRegistration | null): void => {
      if (settled) return;
      settled = true;
      window.clearTimeout(timer);
      resolve(registration);
    };
    const timer = window.setTimeout(() => finish(null), timeoutMs);
    try {
      navigator.serviceWorker.ready.then(
        (registration) => finish(registration ?? null),
        () => finish(null),
      );
    } catch {
      finish(null);
    }
  });
}

async function existingSubscription(
  registration: ServiceWorkerRegistration | null,
): Promise<PushSubscription | null> {
  if (!registration || !('pushManager' in registration) || !registration.pushManager) return null;
  try {
    return await registration.pushManager.getSubscription();
  } catch {
    return null;
  }
}

function subscriptionPayload(subscription: PushSubscription): Record<string, unknown> {
  try {
    if (typeof subscription.toJSON === 'function') {
      const json = subscription.toJSON();
      if (json && typeof json === 'object') return json as unknown as Record<string, unknown>;
    }
  } catch {
    /* fall through to minimal payload */
  }
  return { endpoint: subscription.endpoint, expirationTime: null, keys: {} };
}

/** Read current call-notification status for this browser/user. */
export async function getPushStatus(): Promise<CallPushStatus> {
  if (!pushBaseReady()) return 'unsupported';
  if (isIosNonStandalone()) return 'needs_install';
  if (!pushApisPresent()) return 'unsupported';
  const config = await configForStatus();
  if (!config.enabled || !config.public_key) return 'disabled';
  const permission = notificationPermission();
  if (permission === 'denied') return 'denied';
  const registration = await waitForReadyRegistration();
  if (!registration) return 'disabled';
  const subscription = await existingSubscription(registration);
  if (subscription && permission === 'granted') return 'subscribed';
  if (permission === 'default') return 'default';
  return 'unsubscribed';
}

/**
 * Request permission from an explicit user gesture, subscribe this browser,
 * and attach the subscription to the signed-in account.
 */
export async function enableCallNotifications(): Promise<CallPushStatus> {
  if (typeof window === 'undefined' || typeof navigator === 'undefined') {
    throw new PushError('unsupported', STATUS_COPY.unsupported);
  }
  if (isTauriRuntime() || !import.meta.env.PROD || window.isSecureContext !== true) {
    throw new PushError('unsupported', STATUS_COPY.unsupported);
  }
  if (isIosNonStandalone()) {
    throw new PushError('needs_install', STATUS_COPY.needs_install);
  }
  if (!pushApisPresent()) {
    throw new PushError('unsupported', STATUS_COPY.unsupported);
  }

  // When status was already loaded and the server is enabled, start the
  // permission request synchronously inside the click gesture (iOS Safari is
  // strict about user activation), then confirm config before subscribing.
  let earlyPermission: Promise<NotificationPermission> | null = null;
  if (
    cachedConfig?.enabled &&
    cachedConfig.public_key &&
    notificationPermission() === 'default' &&
    typeof Notification.requestPermission === 'function'
  ) {
    earlyPermission = Notification.requestPermission().catch(() => 'denied' as NotificationPermission);
  }

  const config = await requestPushConfig();
  if (!config.enabled || !config.public_key) {
    throw new PushError('disabled', STATUS_COPY.disabled);
  }
  if (notificationPermission() === 'denied') {
    throw new PushError('permission-denied', STATUS_COPY.denied);
  }
  let permission: NotificationPermission;
  if (notificationPermission() === 'granted') {
    permission = 'granted';
  } else if (earlyPermission) {
    permission = await earlyPermission;
  } else if (typeof Notification.requestPermission === 'function') {
    permission = await Notification.requestPermission();
  } else {
    permission = 'denied';
  }
  if (permission !== 'granted') {
    throw new PushError('permission-denied', STATUS_COPY.denied);
  }

  const registration = await waitForReadyRegistration();
  if (!registration) {
    throw new PushError('subscription-failed', "Couldn't enable call notifications. Try again.");
  }
  let subscription = await existingSubscription(registration);
  let created = false;
  if (!subscription) {
    try {
      subscription = await registration.pushManager.subscribe({
        userVisibleOnly: true,
        applicationServerKey: urlBase64ToUint8Array(config.public_key),
      });
      created = true;
    } catch {
      if (notificationPermission() === 'denied') {
        throw new PushError('permission-denied', STATUS_COPY.denied);
      }
      throw new PushError('subscription-failed', "Couldn't enable call notifications. Try again.");
    }
  }

  try {
    await authedRequest<unknown>('/v1/push/subscriptions', {
      method: 'POST',
      body: subscriptionPayload(subscription),
    });
  } catch (error) {
    if (created) {
      try {
        await subscription.unsubscribe();
      } catch {
        /* best-effort rollback of the browser-only subscription */
      }
    }
    throw error;
  }
  return 'subscribed';
}

/**
 * Remove this endpoint from the current account and unsubscribe the browser
 * subscription locally. Both are attempted even if one fails.
 */
export async function disableCallNotifications(): Promise<CallPushStatus> {
  if (!isWebPushSupported()) {
    const status = await getPushStatus();
    if (status === 'needs_install' || status === 'unsupported') return status;
  }
  const registration = await waitForReadyRegistration();
  if (!registration) {
    throw new PushError('disabled', STATUS_COPY.disabled);
  }
  const subscription = await existingSubscription(registration);
  if (!subscription) return 'unsubscribed';

  let failure: unknown = null;
  try {
    await authedRequest<void>('/v1/push/subscriptions', {
      method: 'DELETE',
      body: { endpoint: subscription.endpoint },
    });
  } catch (error) {
    failure = error;
  }
  try {
    await subscription.unsubscribe();
  } catch (error) {
    if (failure === null) failure = error;
  }
  if (failure !== null) throw failure;
  return 'unsubscribed';
}

/**
 * Silently re-attach an existing browser subscription after login/restore.
 * Never prompts; ignores all failures (including disabled server config).
 */
export async function syncCallPushSubscription(): Promise<void> {
  if (!isWebPushSupported()) return;
  if (notificationPermission() !== 'granted') return;
  try {
    const config = await requestPushConfig();
    if (!config.enabled || !config.public_key) return;
    const registration = await waitForReadyRegistration();
    if (!registration) return;
    const subscription = await existingSubscription(registration);
    if (!subscription) return;
    await authedRequest<unknown>('/v1/push/subscriptions', {
      method: 'POST',
      body: subscriptionPayload(subscription),
    });
  } catch (error) {
    console.debug('[vimto] call push auto-sync skipped', error);
  }
}

/**
 * Logout / switch-account cleanup: best-effort DELETE this endpoint using the
 * current access token. Deliberately does NOT call subscription.unsubscribe()
 * so browser permission + subscription stay available for silent re-sync.
 */
export async function detachCallPushEndpoint(accessToken: string | null): Promise<void> {
  if (!accessToken) return;
  if (typeof window === 'undefined' || typeof navigator === 'undefined') return;
  if (isTauriRuntime() || !import.meta.env.PROD || window.isSecureContext !== true) return;
  if (!('serviceWorker' in navigator)) return;
  try {
    const registration = await waitForReadyRegistration(2500);
    if (!registration) return;
    const subscription = await existingSubscription(registration);
    if (!subscription) return;
    await apiRequest<void>('/v1/push/subscriptions', {
      method: 'DELETE',
      body: { endpoint: subscription.endpoint },
      accessToken,
      timeoutMs: 4000,
    });
  } catch (error) {
    console.debug('[vimto] call push logout cleanup skipped', error);
  }
}

/** Human copy for call-notification action failures (429/503/400/network/permission). */
export function describePushError(error: unknown): string {
  if (error instanceof PushError) {
    switch (error.reason) {
      case 'unsupported':
        return STATUS_COPY.unsupported;
      case 'needs_install':
        return STATUS_COPY.needs_install;
      case 'disabled':
        return STATUS_COPY.disabled;
      case 'permission-denied':
        return STATUS_COPY.denied;
      case 'subscription-failed':
      default:
        return "Couldn't enable call notifications. Try again.";
    }
  }
  if (error instanceof ApiError) {
    if (error.isConnectivityError) {
      return isOffline()
        ? "You're offline. Connect to the internet to change call notifications."
        : "Can't reach Vimto right now. Try again in a moment.";
    }
    if (error.status === 429) return rateLimitMessage(error.retryAfterSecs);
    if (error.status === 503 || error.code === 'SERVICE_UNAVAILABLE') return STATUS_COPY.disabled;
    if (error.status === 404) return STATUS_COPY.disabled;
    if (error.status === 400) return error.message || "Couldn't change call notifications. Try again.";
  }
  return "Couldn't change call notifications. Try again.";
}

// ---------------------------------------------------------------------------
// Shared in-memory UI store
// ---------------------------------------------------------------------------

interface PushStoreSnapshot {
  status: CallPushUiStatus;
  busy: boolean;
  error: string | null;
  cooldownUntil: number | null;
}

const INITIAL_PUSH_SNAPSHOT: PushStoreSnapshot = {
  status: 'loading',
  busy: false,
  error: null,
  cooldownUntil: null,
};

let pushSnapshot: PushStoreSnapshot = INITIAL_PUSH_SNAPSHOT;
const pushListeners = new Set<() => void>();

function emitPush(): void {
  for (const listener of Array.from(pushListeners)) {
    try {
      listener();
    } catch {
      /* keep other subscribers alive */
    }
  }
}

function setPushSnapshot(patch: Partial<PushStoreSnapshot>): void {
  pushSnapshot = { ...pushSnapshot, ...patch };
  emitPush();
}

function subscribePush(listener: () => void): () => void {
  pushListeners.add(listener);
  return () => {
    pushListeners.delete(listener);
  };
}

function getPushSnapshot(): PushStoreSnapshot {
  return pushSnapshot;
}

let statusRefreshInFlight: Promise<CallPushStatus> | null = null;

/** Refresh shared status (coalesced while in flight). */
export function refreshCallPushStatus(): Promise<CallPushStatus> {
  if (statusRefreshInFlight) return statusRefreshInFlight;
  const task = getPushStatus()
    .then((status) => {
      setPushSnapshot({ status });
      return status;
    })
    .catch((error) => {
      console.debug('[vimto] call push status unavailable', error);
      setPushSnapshot({ status: 'disabled' });
      return 'disabled' as CallPushStatus;
    })
    .finally(() => {
      if (statusRefreshInFlight === task) statusRefreshInFlight = null;
    });
  statusRefreshInFlight = task;
  return task;
}

export interface CallPushController {
  status: CallPushUiStatus;
  busy: boolean;
  error: string | null;
  cooldownRemaining: number;
  enable: () => Promise<void>;
  disable: () => Promise<void>;
  refresh: () => Promise<CallPushStatus>;
}

export function useCallPushNotifications(pushToast?: PushToast): CallPushController {
  const snapshot = useSyncExternalStore(subscribePush, getPushSnapshot, () => INITIAL_PUSH_SNAPSHOT);
  const [now, setNow] = useState<number>(() => Date.now());

  useEffect(() => {
    void refreshCallPushStatus();
  }, []);

  useEffect(() => {
    if (snapshot.cooldownUntil === null) return;
    setNow(Date.now());
    const timer = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(timer);
  }, [snapshot.cooldownUntil]);

  const cooldownRemaining =
    snapshot.cooldownUntil === null ? 0 : Math.max(0, Math.ceil((snapshot.cooldownUntil - now) / 1000));

  const enable = useCallback(async (): Promise<void> => {
    if (pushSnapshot.busy) return;
    setPushSnapshot({ busy: true, error: null });
    try {
      await enableCallNotifications();
      setPushSnapshot({ busy: false, status: 'subscribed', error: null, cooldownUntil: null });
      pushToast?.('success', 'Call notifications enabled on this device.');
    } catch (error) {
      const message = describePushError(error);
      const cooldownUntil =
        error instanceof ApiError &&
        error.status === 429 &&
        error.retryAfterSecs !== null &&
        error.retryAfterSecs > 0
          ? Date.now() + error.retryAfterSecs * 1000
          : null;
      const status = await getPushStatus().catch(() => pushSnapshot.status);
      setPushSnapshot({ busy: false, status, error: message, cooldownUntil });
      pushToast?.('error', message);
    }
  }, [pushToast]);

  const disable = useCallback(async (): Promise<void> => {
    if (pushSnapshot.busy) return;
    setPushSnapshot({ busy: true, error: null });
    try {
      await disableCallNotifications();
      const status = await getPushStatus().catch(() => 'unsubscribed' as CallPushStatus);
      setPushSnapshot({ busy: false, status, error: null, cooldownUntil: null });
      pushToast?.('info', 'Call notifications turned off.');
    } catch (error) {
      const message = describePushError(error);
      const cooldownUntil =
        error instanceof ApiError &&
        error.status === 429 &&
        error.retryAfterSecs !== null &&
        error.retryAfterSecs > 0
          ? Date.now() + error.retryAfterSecs * 1000
          : null;
      const status = await getPushStatus().catch(() => pushSnapshot.status);
      setPushSnapshot({ busy: false, status, error: message, cooldownUntil });
      pushToast?.('error', message);
    }
  }, [pushToast]);

  const error =
    cooldownRemaining > 0 ? `Too many attempts. Try again in ${formatRetryAfter(cooldownRemaining)}.` : snapshot.error;

  return {
    status: snapshot.status,
    busy: snapshot.busy,
    error,
    cooldownRemaining,
    enable,
    disable,
    refresh: refreshCallPushStatus,
  };
}
