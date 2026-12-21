// In-memory session + serialized (single-flight) token refresh.
//
// Security rules (docs/adr/0004-auth-tokens-and-ws-tickets.md):
// - The access token exists ONLY in this module's memory and in React state.
// - The refresh token is mirrored here for the current page session and persisted
//   only through OS secure storage (lib/secure-store.ts), never web storage.
// - Refresh tokens rotate on every use and reuse revokes the whole family, so
//   concurrent 401s MUST share one refresh request. `refreshAccessToken()`
//   coalesces callers onto a single in-flight promise.
// - Transient failures (offline/timeout/5xx/429) keep the tokens so the user can
//   retry; only a rejected refresh (400/401/403) clears the session.

import { ApiError, apiRequest, type ApiRequestOptions } from '../../lib/api';
import { refresh as requestTokenRefresh, type AuthSession } from '../../lib/auth-api';
import { clearRefreshToken, isTauriRuntime, storeRefreshToken } from '../../lib/secure-store';

let accessToken: string | null = null;
let refreshToken: string | null = null;
/** Incremented whenever the session is replaced or cleared; guards stale async work. */
let sessionGeneration = 0;
let refreshInFlight: Promise<string> | null = null;
let sessionExpiredListener: (() => void) | null = null;

/** The provider registers a callback so expiry (from authedRequest) can flip UI state. */
export function setSessionExpiredListener(listener: (() => void) | null): void {
  sessionExpiredListener = listener;
}

/** Replace the in-memory tokens after login, register auto-login or refresh. */
export function applySessionTokens(session: Pick<AuthSession, 'access_token' | 'refresh_token'>): void {
  sessionGeneration += 1;
  accessToken = session.access_token;
  refreshToken = session.refresh_token;
}

/** Clear in-memory tokens (access + refresh). Does not touch secure storage. */
export function clearSessionTokens(): void {
  sessionGeneration += 1;
  accessToken = null;
  refreshToken = null;
}

export function getAccessToken(): string | null {
  return accessToken;
}

export function getRefreshToken(): string | null {
  return refreshToken;
}

function sessionExpiredError(): ApiError {
  return new ApiError('Your session has expired. Sign in again.', {
    status: 401,
    code: 'SESSION_EXPIRED',
    kind: 'http',
  });
}

function isRejectedRefresh(error: ApiError): boolean {
  return error.status === 400 || error.status === 401 || error.status === 403;
}

/**
 * Clear memory + secure storage and notify the provider. Used when the server
 * rejects the refresh token (expired, revoked, or reused → family revoked).
 */
function expireSession(): never {
  clearSessionTokens();
  void clearRefreshToken().catch((error: unknown) => {
    console.warn('[vimto] Could not clear the saved session from secure storage.', error);
  });
  sessionExpiredListener?.();
  throw sessionExpiredError();
}

/**
 * Persist the refresh token (initial or rotated). Never throws: the user stays
 * signed in for this page session even if OS storage refuses the write.
 * Returns whether the token was persisted.
 */
export async function persistRefreshToken(token: string): Promise<boolean> {
  try {
    await storeRefreshToken(token);
    // Browser dev keeps the token in memory only, so the session is not persistent there.
    return isTauriRuntime();
  } catch (error) {
    console.warn('[vimto] Could not save the session to secure storage.', error);
    return false;
  }
}

/** Best-effort removal of the persisted refresh token. */
export async function discardPersistedRefreshToken(): Promise<void> {
  try {
    await clearRefreshToken();
  } catch (error) {
    console.warn('[vimto] Could not clear the saved session from secure storage.', error);
  }
}

/**
 * Single-flight refresh for authenticated requests.
 * All concurrent callers await the same request, so the rotating refresh token
 * is only ever presented once. Resolves with the new access token.
 */
export function refreshAccessToken(): Promise<string> {
  if (refreshInFlight) return refreshInFlight;

  const task = runRefresh();
  refreshInFlight = task;
  const release = (): void => {
    if (refreshInFlight === task) refreshInFlight = null;
  };
  task.then(release, release);
  return task;
}

async function runRefresh(): Promise<string> {
  const presented = refreshToken;
  if (!presented) expireSession();

  const startedAt = sessionGeneration;
  let session: AuthSession;
  try {
    session = await requestTokenRefresh(presented);
  } catch (error) {
    if (sessionGeneration !== startedAt) {
      // The user signed out or switched accounts while the refresh was in flight.
      throw sessionExpiredError();
    }
    if (error instanceof ApiError && isRejectedRefresh(error)) {
      expireSession();
    }
    // Transient failure: keep the refresh token so the user can retry.
    throw error;
  }

  if (sessionGeneration !== startedAt) {
    throw sessionExpiredError();
  }

  applySessionTokens(session);
  // Rotation: always replace the stored token with the newly issued one.
  await persistRefreshToken(session.refresh_token);
  return session.access_token;
}

export type AuthedRequestOptions = Omit<ApiRequestOptions, 'accessToken'>;

/**
 * Authenticated JSON request with one transparent refresh-and-retry on 401.
 * - 401 → single-flight refresh → retry once with the new access token.
 * - Refresh rejected → session cleared → provider returns to Login with an expiry notice.
 * - Refresh failed transiently (offline) → token kept, the transport error is thrown.
 * - Retry still 401 → session expired.
 */
export async function authedRequest<T>(path: string, options: AuthedRequestOptions = {}): Promise<T> {
  const token = accessToken;
  if (!token) expireSession();

  try {
    return await apiRequest<T>(path, { ...options, accessToken: token });
  } catch (error) {
    if (!(error instanceof ApiError) || error.status !== 401) throw error;
  }

  const freshToken = await refreshAccessToken();

  try {
    return await apiRequest<T>(path, { ...options, accessToken: freshToken });
  } catch (error) {
    if (error instanceof ApiError && error.status === 401) expireSession();
    throw error;
  }
}
