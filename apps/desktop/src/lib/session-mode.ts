// Session transport mode selection.
//
// Hosted web builds can opt into HttpOnly cookie sessions with
// `VITE_WEB_COOKIE_SESSIONS=true`. The flag is ignored inside Tauri: the
// Windows/macOS/Linux desktop app always keeps the OS keyring + refresh-token
// body flow unchanged.

import { isTauriRuntime } from './secure-store';

/** True only for non-Tauri builds compiled with VITE_WEB_COOKIE_SESSIONS=true. */
export function usesWebCookieSessions(): boolean {
  return import.meta.env.VITE_WEB_COOKIE_SESSIONS === 'true' && !isTauriRuntime();
}
