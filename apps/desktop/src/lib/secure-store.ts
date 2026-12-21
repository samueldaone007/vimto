// Secure storage adapter for the refresh token.
//
// Tauri runtime: the token is stored through the Rust `secure_store` commands in
// OS credential storage (Windows Credential Manager / macOS Keychain / Linux
// Secret Service). Nothing is written to the file system or web storage.
//
// Plain-browser dev (Vite in a browser, no Tauri): there is no OS keychain, so the
// refresh token is kept in a module-level variable only. It is lost on reload —
// dev-only fallback; browser web storage is never used for tokens.
//
// All Tauri calls are serialized through one promise queue. This matters for two
// reasons:
// 1. Ordering: a rotated token write must never land after a logout clear. With a
//    queue, calls execute in invocation order (store → clear leaves storage empty).
// 2. The `keyring` crate documents that concurrent access from multiple threads can
//    fail on Windows and DBus-based stores; IPC commands each run on a blocking
//    worker thread, so the frontend serializes them.

import { invoke, isTauri } from '@tauri-apps/api/core';

const browserDevFallback: { refreshToken: string | null } = { refreshToken: null };
let tauriQueue: Promise<unknown> = Promise.resolve();

function enqueueTauri<T>(operation: () => Promise<T>): Promise<T> {
  const next = tauriQueue.then(operation, operation);
  tauriQueue = next.then(
    () => undefined,
    () => undefined,
  );
  return next;
}

/** True when running inside the Tauri webview (native secure storage is available). */
export function isTauriRuntime(): boolean {
  try {
    if (typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window) return true;
    return isTauri();
  } catch {
    return false;
  }
}

/** Load the stored refresh token, or null when none is saved. */
export async function loadRefreshToken(): Promise<string | null> {
  if (!isTauriRuntime()) return browserDevFallback.refreshToken;
  const token = await enqueueTauri(() => invoke<string | null>('load_refresh_token'));
  return typeof token === 'string' && token.length > 0 ? token : null;
}

/** Store (or rotate) the refresh token. Rejects if OS secure storage is unavailable. */
export async function storeRefreshToken(token: string): Promise<void> {
  if (!isTauriRuntime()) {
    browserDevFallback.refreshToken = token;
    return;
  }
  await enqueueTauri(() => invoke<void>('store_refresh_token', { token }));
}

/** Remove the stored refresh token. Safe to call when nothing is stored. */
export async function clearRefreshToken(): Promise<void> {
  browserDevFallback.refreshToken = null;
  if (!isTauriRuntime()) return;
  await enqueueTauri(() => invoke<void>('clear_refresh_token'));
}
