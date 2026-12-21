// Auth state machine + actions.
//
// Discriminated union (no mutually-exclusive booleans):
//   restoring → restore-failed (retryable, token kept)
//             → unauthenticated (no token, rejected token, logout, expiry)
//             → authenticated (user + tokens in memory)
//
// StrictMode note: the mount effect runs twice in development. `retryRestore`
// shares one in-flight restore promise, so the rotating refresh token is only
// presented once (a duplicate refresh would look like token reuse and revoke the
// whole session family server-side).

import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import { API_BASE_URL, ApiError } from '../../lib/api';
import {
  login as requestLogin,
  logout as requestLogout,
  parseUserEnvelope,
  refresh as requestRefresh,
  register as requestRegister,
  type LoginInput,
  type ProfilePatch,
  type PublicUser,
  type RegisterInput,
} from '../../lib/auth-api';
import { loadRefreshToken } from '../../lib/secure-store';
import { detachCallPushEndpoint } from '../../lib/push';
import { usesWebCookieSessions } from '../../lib/session-mode';
import {
  applySessionTokens,
  authedRequest,
  clearSessionTokens,
  discardPersistedRefreshToken,
  getAccessToken,
  getRefreshToken,
  persistRefreshToken,
  setSessionExpiredListener,
  type AuthedRequestOptions,
} from './session';

export interface AuthNotice {
  tone: 'success' | 'info' | 'warning';
  message: string;
}

export type AuthState =
  | { status: 'restoring' }
  | { status: 'restore-failed'; kind: 'connectivity' | 'server'; detail: string }
  | { status: 'unauthenticated'; notice: AuthNotice | null; suggestedUsername: string | null }
  | { status: 'authenticated'; user: PublicUser; sessionPersisted: boolean };

export interface RegisterResult {
  autoSignedIn: boolean;
}

export interface AuthContextValue {
  state: AuthState;
  login: (input: LoginInput) => Promise<void>;
  register: (input: RegisterInput) => Promise<RegisterResult>;
  logout: () => Promise<void>;
  updateProfile: (patch: ProfilePatch) => Promise<PublicUser>;
  retryRestore: () => void;
  useDifferentAccount: () => Promise<void>;
  clearNotice: () => void;
  authedFetch: <T>(path: string, options?: AuthedRequestOptions) => Promise<T>;
}

const AuthContext = createContext<AuthContextValue | null>(null);

const SESSION_EXPIRED_NOTICE: AuthNotice = {
  tone: 'warning',
  message: 'Your session has expired. Sign in again.',
};

/**
 * Best-effort server-side revoke that runs in the background after the local
 * session is already gone. The access token lives only ~15 minutes, so an idle
 * user's token may already be rejected with 401; in that case rotate once with
 * the snapshot refresh token and revoke the replacement. Never touches module
 * session state and never throws.
 */
async function revokeServerSession(refreshToken: string, accessToken: string): Promise<void> {
  try {
    await requestLogout(refreshToken, accessToken);
    return;
  } catch (error) {
    if (!(error instanceof ApiError) || error.status !== 401) return;
  }
  try {
    const rotated = await requestRefresh(refreshToken);
    await requestLogout(rotated.refresh_token, rotated.access_token);
  } catch {
    /* best-effort: the local session is already cleared */
  }
}

/**
 * Hosted-web cookie-mode best-effort revoke: `POST /v1/auth/logout` with `{}`
 * and credentials include (server clears the HttpOnly cookie). If the access
 * token is missing or expired (401), rotate once through the cookie refresh
 * endpoint and retry the revoke. Never touches module session state and never
 * throws; local state is already cleared before this runs.
 */
async function revokeCookieServerSession(accessToken: string | null): Promise<void> {
  let token = accessToken;
  if (!token) {
    try {
      const rotated = await requestRefresh();
      token = rotated.access_token;
    } catch {
      return;
    }
  }
  try {
    await requestLogout(null, token);
    return;
  } catch (error) {
    if (!(error instanceof ApiError) || error.status !== 401) return;
  }
  try {
    const rotated = await requestRefresh();
    await requestLogout(null, rotated.access_token);
  } catch {
    /* best-effort: the local session is already cleared */
  }
}

function isRejectedRefresh(error: unknown): boolean {
  return (
    error instanceof ApiError &&
    (error.status === 400 || error.status === 401 || error.status === 403)
  );
}

export function AuthProvider({ children }: { children: ReactNode }) {
  const [state, setState] = useState<AuthState>({ status: 'restoring' });
  const restoreInFlight = useRef<Promise<void> | null>(null);
  /** True once this JS lifetime has held an authenticated session (quiet-start rule). */
  const hadSessionRef = useRef(false);

  // A rejected refresh discovered by authedFetch flips the UI back to Login.
  useEffect(() => {
    setSessionExpiredListener(() => {
      setState({ status: 'unauthenticated', notice: SESSION_EXPIRED_NOTICE, suggestedUsername: null });
    });
    return () => setSessionExpiredListener(null);
  }, []);

  const runRestore = useCallback(async (): Promise<void> => {
    setState({ status: 'restoring' });

    if (usesWebCookieSessions()) {
      // Hosted web cookie mode: the HttpOnly cookie is the refresh credential.
      // Always try `{}` refresh; on first visit a 401 is a quiet logged-out start.
      try {
        const session = await requestRefresh();
        applySessionTokens(session);
        hadSessionRef.current = true;
        setState({ status: 'authenticated', user: session.user, sessionPersisted: true });
      } catch (error) {
        if (isRejectedRefresh(error)) {
          clearSessionTokens();
          const notice = hadSessionRef.current ? SESSION_EXPIRED_NOTICE : null;
          hadSessionRef.current = false;
          setState({ status: 'unauthenticated', notice, suggestedUsername: null });
          return;
        }
        // Transient (offline, timeout, 5xx, 429): keep the cookie and offer Retry.
        const connectivity = !(error instanceof ApiError) || error.isConnectivityError;
        setState({
          status: 'restore-failed',
          kind: connectivity ? 'connectivity' : 'server',
          detail: error instanceof ApiError ? error.message : 'Unknown error',
        });
      }
      return;
    }

    let stored: string | null;
    try {
      stored = await loadRefreshToken();
    } catch (error) {
      // Reading secure storage failed (not a rejected session): never wipe it here.
      console.warn('[vimto] Could not read the saved session from secure storage.', error);
      setState({ status: 'unauthenticated', notice: null, suggestedUsername: null });
      return;
    }

    if (!stored) {
      setState({ status: 'unauthenticated', notice: null, suggestedUsername: null });
      return;
    }

    try {
      const session = await requestRefresh(stored);
      applySessionTokens(session);
      const persisted = session.refresh_token ? await persistRefreshToken(session.refresh_token) : false;
      hadSessionRef.current = true;
      setState({ status: 'authenticated', user: session.user, sessionPersisted: persisted });
    } catch (error) {
      if (isRejectedRefresh(error)) {
        clearSessionTokens();
        await discardPersistedRefreshToken();
        setState({ status: 'unauthenticated', notice: SESSION_EXPIRED_NOTICE, suggestedUsername: null });
        return;
      }
      // Transient (offline, timeout, 5xx, 429): keep the stored token and offer Retry.
      const connectivity = !(error instanceof ApiError) || error.isConnectivityError;
      setState({
        status: 'restore-failed',
        kind: connectivity ? 'connectivity' : 'server',
        detail: error instanceof ApiError ? error.message : 'Unknown error',
      });
    }
  }, []);

  const retryRestore = useCallback((): void => {
    if (restoreInFlight.current) return;
    const attempt = runRestore().finally(() => {
      if (restoreInFlight.current === attempt) restoreInFlight.current = null;
    });
    restoreInFlight.current = attempt;
  }, [runRestore]);

  useEffect(() => {
    retryRestore();
  }, [retryRestore]);

  const login = useCallback(async (input: LoginInput): Promise<void> => {
    const cookieMode = usesWebCookieSessions();
    const session = await requestLogin({
      username: input.username.trim().toLowerCase(),
      password: input.password,
    });
    applySessionTokens(session);
    // Cookie mode: the server set the HttpOnly cookie with this response; never
    // pass or persist the response's refresh_token in JS (sessionPersisted = true
    // because the session persists via cookie, not web storage/keyring).
    const persisted = cookieMode
      ? true
      : session.refresh_token
        ? await persistRefreshToken(session.refresh_token)
        : false;
    hadSessionRef.current = true;
    setState({ status: 'authenticated', user: session.user, sessionPersisted: persisted });
  }, []);

  const register = useCallback(
    async (input: RegisterInput): Promise<RegisterResult> => {
      const username = input.username.trim().toLowerCase();
      // 201: account created. Keep the password only long enough for the immediate
      // sign-in below; it is never stored or logged.
      await requestRegister({
        username,
        display_name: input.display_name.trim(),
        password: input.password,
        registration_code: input.registration_code.trim(),
      });

      try {
        await login({ username, password: input.password });
        return { autoSignedIn: true };
      } catch {
        // The account exists; if the automatic sign-in fails (rate limit, offline,
        // server hiccup) land on Login with the username prefilled and a clear notice.
        clearSessionTokens();
        setState({
          status: 'unauthenticated',
          notice: { tone: 'success', message: 'Account created. Sign in to continue.' },
          suggestedUsername: username,
        });
        return { autoSignedIn: false };
      }
    },
    [login],
  );

  const logout = useCallback(async (): Promise<void> => {
    const access = getAccessToken();
    const refresh = getRefreshToken();
    const cookieMode = usesWebCookieSessions();
    // Best-effort: remove this browser endpoint from the signed-out account's
    // push subscriptions before the access token is cleared. Local permission
    // and PushManager subscription are kept for silent re-sync on next login.
    void detachCallPushEndpoint(access);
    clearSessionTokens();
    hadSessionRef.current = false;
    setState({
      status: 'unauthenticated',
      notice: { tone: 'info', message: 'Signed out.' },
      suggestedUsername: null,
    });
    if (cookieMode) {
      // Server clears the HttpOnly cookie; local state is already gone so a
      // network failure can never leave the user signed in locally.
      void revokeCookieServerSession(access);
      return;
    }
    // Clear local secure storage first; the server revoke is best-effort and must
    // never block signing out (e.g. offline).
    await discardPersistedRefreshToken();
    if (access && refresh) {
      void revokeServerSession(refresh, access);
    }
  }, []);

  const updateProfile = useCallback(async (patch: ProfilePatch): Promise<PublicUser> => {
    const payload = await authedRequest<unknown>('/v1/users/me', { method: 'PATCH', body: patch });
    const user = parseUserEnvelope(payload, `${API_BASE_URL}/v1/users/me`);
    setState((current) => (current.status === 'authenticated' ? { ...current, user } : current));
    return user;
  }, []);

  const useDifferentAccount = useCallback(async (): Promise<void> => {
    // Deliberate escape hatch from the restore-failed screen: drop the saved
    // session on this device without touching any other session.
    const access = getAccessToken();
    const cookieMode = usesWebCookieSessions();
    void detachCallPushEndpoint(access);
    clearSessionTokens();
    hadSessionRef.current = false;
    if (cookieMode) {
      // Best-effort cookie logout; local state is cleared even if offline.
      void revokeCookieServerSession(access);
      setState({ status: 'unauthenticated', notice: null, suggestedUsername: null });
      return;
    }
    await discardPersistedRefreshToken();
    setState({ status: 'unauthenticated', notice: null, suggestedUsername: null });
  }, []);

  const clearNotice = useCallback((): void => {
    setState((current) =>
      current.status === 'unauthenticated' && current.notice ? { ...current, notice: null } : current,
    );
  }, []);

  const value = useMemo<AuthContextValue>(
    () => ({
      state,
      login,
      register,
      logout,
      updateProfile,
      retryRestore,
      useDifferentAccount,
      clearNotice,
      authedFetch: authedRequest,
    }),
    [state, login, register, logout, updateProfile, retryRestore, useDifferentAccount, clearNotice],
  );

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}

export function useAuth(): AuthContextValue {
  const context = useContext(AuthContext);
  if (!context) {
    throw new Error('useAuth must be used inside <AuthProvider>.');
  }
  return context;
}
