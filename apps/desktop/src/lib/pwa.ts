// PWA registration + install hints. Web-only feature surface:
// - Service worker registers only in production builds outside Tauri.
// - Android/desktop Chrome `beforeinstallprompt` is captured for an
//   "Install app" menu item.
// - iOS Safari gets a quiet, dismissible Home Screen hint.
// All state is in-memory (no web storage), and nothing runs inside Tauri.

import { useSyncExternalStore } from 'react';
import { isTauriRuntime } from './secure-store';

interface BeforeInstallPromptEvent extends Event {
  prompt: () => Promise<void>;
  userChoice: Promise<{ outcome: 'accepted' | 'dismissed'; platform: string }>;
}

interface NavigatorWithStandalone extends Navigator {
  standalone?: boolean;
}

let initialized = false;
let deferredPrompt: BeforeInstallPromptEvent | null = null;
let iosHintDismissed = false;
let snapshotVersion = 0;
const listeners = new Set<() => void>();

function notify(): void {
  snapshotVersion += 1;
  for (const listener of Array.from(listeners)) {
    try {
      listener();
    } catch {
      // Keep other subscribers alive.
    }
  }
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function getSnapshot(): number {
  return snapshotVersion;
}

function webInstallUiEnabled(): boolean {
  return import.meta.env.PROD && !isTauriRuntime();
}

export function isStandaloneDisplay(): boolean {
  if (typeof window === 'undefined') return false;
  try {
    const standalone = (navigator as NavigatorWithStandalone).standalone === true;
    const media =
      typeof window.matchMedia === 'function' &&
      window.matchMedia('(display-mode: standalone)').matches;
    return standalone || media;
  } catch {
    return false;
  }
}

function isIosSafari(): boolean {
  if (typeof navigator === 'undefined') return false;
  const ua = navigator.userAgent || '';
  const iosDevice =
    /iPad|iPhone|iPod/.test(ua) ||
    (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
  if (!iosDevice) return false;
  // Other iOS browsers include their own token; Safari does not.
  if (/CriOS|FxiOS|EdgiOS|OPiOS|DuckDuckGo|GSA/.test(ua)) return false;
  return /Safari\//.test(ua) || navigator.maxTouchPoints > 1;
}

/** Bind one-time global listeners. Safe to call on every app start. */
export function initPwa(): void {
  if (initialized || typeof window === 'undefined') return;
  initialized = true;
  if (!webInstallUiEnabled()) return;

  window.addEventListener('beforeinstallprompt', (event) => {
    event.preventDefault();
    if (isStandaloneDisplay()) return;
    deferredPrompt = event as BeforeInstallPromptEvent;
    notify();
  });

  window.addEventListener('appinstalled', () => {
    deferredPrompt = null;
    iosHintDismissed = true;
    notify();
  });
}

/** Register the production service worker (never in dev or Tauri). */
export function registerServiceWorker(): void {
  if (!import.meta.env.PROD || isTauriRuntime()) return;
  if (typeof navigator === 'undefined' || !('serviceWorker' in navigator)) return;

  const register = (): void => {
    navigator.serviceWorker
      .register('/sw.js')
      .then((registration) => {
        const inspectInstalling = (): void => {
          const installing = registration.installing;
          if (!installing) return;
          installing.addEventListener('statechange', () => {
            if (installing.state === 'installed' && navigator.serviceWorker.controller) {
              console.debug('[vimto] service worker update installed');
            }
          });
        };
        if (registration.installing) inspectInstalling();
        registration.addEventListener('updatefound', inspectInstalling);
      })
      .catch((error) => {
        console.debug('[vimto] service worker registration skipped', error);
      });
  };

  if (document.readyState === 'complete') register();
  else window.addEventListener('load', register, { once: true });
}

export interface PwaInstallState {
  /** Android/desktop Chrome install prompt is available right now. */
  canInstall: boolean;
  /** Prompt the captured install flow. No-op when unavailable. */
  promptInstall: () => Promise<void>;
  /** Quiet iOS Safari Home Screen hint should be shown. */
  showIosHint: boolean;
  dismissIosHint: () => void;
}

export function usePwaInstall(): PwaInstallState {
  useSyncExternalStore(subscribe, getSnapshot, () => 0);
  const available = webInstallUiEnabled() && !isStandaloneDisplay();

  async function promptInstall(): Promise<void> {
    const promptEvent = deferredPrompt;
    if (!promptEvent) return;
    deferredPrompt = null;
    notify();
    try {
      await promptEvent.prompt();
      await promptEvent.userChoice;
    } catch (error) {
      console.debug('[vimto] install prompt unavailable', error);
    }
  }

  function dismissIosHint(): void {
    if (!iosHintDismissed) {
      iosHintDismissed = true;
      notify();
    }
  }

  return {
    canInstall: available && deferredPrompt !== null,
    promptInstall,
    showIosHint: available && !iosHintDismissed && isIosSafari(),
    dismissIosHint,
  };
}
