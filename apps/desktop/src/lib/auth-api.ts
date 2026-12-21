// Typed auth + user API functions (Phase 1 contract).
// All request/response shapes are snake_case JSON; responses are parsed with
// runtime type guards instead of blind casts so malformed payloads surface as
// ApiError('parse') rather than crashing the UI.

import { API_BASE_URL, ApiError, apiRequest } from './api';
import { usesWebCookieSessions } from './session-mode';

export interface PublicUser {
  id: string;
  username: string;
  display_name: string;
  avatar_url: string | null;
  bio: string | null;
  created_at: string;
}

export interface AuthSession {
  access_token: string;
  /**
   * Present only in Tauri/native + plain-browser dev mode. In hosted web cookie
   * mode the refresh token is ignored and never retained in JS (`null`).
   */
  refresh_token: string | null;
  token_type: string;
  expires_in: number;
  user: PublicUser;
}

export interface RegisterInput {
  username: string;
  display_name: string;
  password: string;
  registration_code: string;
}

export interface LoginInput {
  username: string;
  password: string;
}

/** PATCH /v1/users/me body. Omitted fields stay unchanged; explicit null clears avatar_url / bio. */
export interface ProfilePatch {
  display_name?: string;
  avatar_url?: string | null;
  bio?: string | null;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

export function parsePublicUser(value: unknown): PublicUser | null {
  if (!isRecord(value)) return null;
  const { id, username, display_name, avatar_url, bio, created_at } = value;
  // IDs are UUID strings per PROTOCOL.md §1; accept a numeric id defensively and coerce to string.
  if (typeof id !== 'string' && typeof id !== 'number') return null;
  if (typeof username !== 'string' || typeof display_name !== 'string' || typeof created_at !== 'string') return null;
  if (avatar_url !== undefined && avatar_url !== null && typeof avatar_url !== 'string') return null;
  if (bio !== undefined && bio !== null && typeof bio !== 'string') return null;
  return {
    id: String(id),
    username,
    display_name,
    avatar_url: typeof avatar_url === 'string' ? avatar_url : null,
    bio: typeof bio === 'string' ? bio : null,
    created_at,
  };
}

/** Validate a `{ "user": PublicUser }` envelope and return the user. */
export function parseUserEnvelope(payload: unknown, url: string = `${API_BASE_URL}/v1/users/me`): PublicUser {
  if (isRecord(payload)) {
    const user = parsePublicUser(payload.user);
    if (user) return user;
  }
  throw new ApiError('Backend returned an unexpected user payload', { kind: 'parse', url });
}

function parseAuthSession(payload: unknown, url: string): AuthSession {
  const cookieMode = usesWebCookieSessions();
  if (isRecord(payload)) {
    const { access_token, refresh_token, token_type, expires_in, user } = payload;
    const parsedUser = parsePublicUser(user);
    const validRefresh = cookieMode || (typeof refresh_token === 'string' && refresh_token.length > 0);
    if (typeof access_token === 'string' && access_token.length > 0 && validRefresh && parsedUser) {
      return {
        access_token,
        // Cookie mode never lets the server's refresh_token value into JS state.
        refresh_token: cookieMode ? null : (refresh_token as string),
        token_type: typeof token_type === 'string' && token_type.length > 0 ? token_type : 'Bearer',
        expires_in: typeof expires_in === 'number' && Number.isFinite(expires_in) ? expires_in : 900,
        user: parsedUser,
      };
    }
  }
  throw new ApiError('Backend returned an unexpected session payload', { kind: 'parse', url });
}

/** POST /v1/auth/register (public) → 201 { user }. Creates the account only; does not sign in. */
export async function register(input: RegisterInput): Promise<PublicUser> {
  const payload = await apiRequest<unknown>('/v1/auth/register', { method: 'POST', body: input });
  return parseUserEnvelope(payload, `${API_BASE_URL}/v1/auth/register`);
}

/** POST /v1/auth/login (public) → 200 { access_token, refresh_token, token_type, expires_in, user }. */
export async function login(input: LoginInput): Promise<AuthSession> {
  const payload = await apiRequest<unknown>('/v1/auth/login', { method: 'POST', body: input });
  return parseAuthSession(payload, `${API_BASE_URL}/v1/auth/login`);
}

/**
 * POST /v1/auth/refresh (public) → 200 rotating session.
 * Native/body mode passes the refresh token in the JSON body. Hosted web cookie
 * mode sends `{}` and relies on the HttpOnly cookie (credentials: 'include') —
 * the response's refresh_token field is ignored. Every successful call rotates
 * the refresh token/cookie; callers MUST serialize refreshes (see
 * features/auth/session.ts).
 */
export async function refresh(refreshToken?: string | null): Promise<AuthSession> {
  const body = usesWebCookieSessions() ? {} : { refresh_token: refreshToken };
  const payload = await apiRequest<unknown>('/v1/auth/refresh', {
    method: 'POST',
    body,
  });
  return parseAuthSession(payload, `${API_BASE_URL}/v1/auth/refresh`);
}

/**
 * POST /v1/auth/logout (auth: Bearer) → 204. Idempotent.
 * Cookie mode sends `{}` and lets the server clear the HttpOnly cookie; native
 * mode revokes the presented refresh token in the body.
 */
export async function logout(
  refreshToken: string | null | undefined,
  accessToken: string,
  timeoutMs = 4_000,
): Promise<void> {
  const body = usesWebCookieSessions() ? {} : { refresh_token: refreshToken };
  await apiRequest<void>('/v1/auth/logout', {
    method: 'POST',
    body,
    accessToken,
    timeoutMs,
  });
}

/** GET /v1/users/me (auth) → 200 { user }. */
export async function getMe(accessToken: string): Promise<PublicUser> {
  const payload = await apiRequest<unknown>('/v1/users/me', { accessToken });
  return parseUserEnvelope(payload, `${API_BASE_URL}/v1/users/me`);
}

/** PATCH /v1/users/me (auth) → 200 { user }. */
export async function updateMe(accessToken: string, patch: ProfilePatch): Promise<PublicUser> {
  const payload = await apiRequest<unknown>('/v1/users/me', { method: 'PATCH', body: patch, accessToken });
  return parseUserEnvelope(payload, `${API_BASE_URL}/v1/users/me`);
}

/** GET /v1/users/{id} (auth) → 200 { user } or 404. */
export async function getUser(id: string, accessToken: string): Promise<PublicUser> {
  const path = `/v1/users/${encodeURIComponent(id)}`;
  const payload = await apiRequest<unknown>(path, { accessToken });
  return parseUserEnvelope(payload, `${API_BASE_URL}${path}`);
}
