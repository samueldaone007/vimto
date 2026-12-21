// HTTP client for the Vimto backend.
// The frontend only talks to the backend through its public HTTP/WS APIs;
// it must never depend on backend internals.
//
// Error contract (docs/PROTOCOL.md §2):
//   non-2xx responses: { "error": { "code": "UPPER_SNAKE_CASE", "message": "..." } }
// Transport failures (offline, CORS, timeout) are surfaced as ApiError with
// kind 'network' | 'timeout' so callers can tell them apart from HTTP errors.
// Caller-initiated aborts (AbortSignal) are re-thrown untouched.

import { usesWebCookieSessions } from './session-mode';

export const API_BASE_URL = (import.meta.env.VITE_API_URL ?? 'http://127.0.0.1:8080').replace(/\/+$/, '');

export interface HealthResponse {
  application: string;
  status: string;
  version: string;
}

export type ApiErrorKind = 'http' | 'network' | 'timeout' | 'parse';

export interface ApiErrorInit {
  status?: number | null;
  code?: string | null;
  retryAfterSecs?: number | null;
  kind?: ApiErrorKind;
  url?: string;
}

/**
 * Error thrown by API helpers.
 * - `status` / `code` are set for HTTP error responses parsed from the error envelope.
 * - `retryAfterSecs` is set for 429 responses when a valid Retry-After header is readable.
 * - `kind` distinguishes HTTP errors from transport (`network`), timeout and malformed payload errors.
 */
export class ApiError extends Error {
  readonly status: number | null;
  readonly code: string | null;
  readonly retryAfterSecs: number | null;
  readonly kind: ApiErrorKind;
  readonly url: string;

  constructor(message: string, init: ApiErrorInit = {}) {
    super(message);
    this.name = 'ApiError';
    this.status = init.status ?? null;
    this.code = init.code ?? null;
    this.retryAfterSecs = init.retryAfterSecs ?? null;
    this.kind = init.kind ?? 'http';
    this.url = init.url ?? '';
  }

  /** True when the request never produced an HTTP response (offline, CORS, DNS, timeout). */
  get isConnectivityError(): boolean {
    return this.kind === 'network' || this.kind === 'timeout';
  }
}

export type ApiRequestOptions = {
  method?: 'GET' | 'POST' | 'PATCH' | 'PUT' | 'DELETE';
  /** JSON request body. Serialized by the helper; never pass pre-stringified JSON. */
  body?: unknown;
  /** Short-lived bearer token. Sent as `Authorization: Bearer <token>`. */
  accessToken?: string | null;
  /** Caller-owned abort signal. Aborts are re-thrown as-is (never wrapped in ApiError). */
  signal?: AbortSignal;
  /** Per-request timeout. Defaults to 15 s; the health probe uses 5 s. */
  timeoutMs?: number;
  headers?: Record<string, string>;
};

const DEFAULT_TIMEOUT_MS = 15_000;
const HEALTH_TIMEOUT_MS = 5_000;
const MAX_RETRY_AFTER_SECS = 86_400;

interface ErrorEnvelope {
  code: string;
  message: string;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function parseErrorEnvelope(text: string): ErrorEnvelope | null {
  if (!text) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return null;
  }
  if (!isRecord(parsed) || !isRecord(parsed.error)) return null;
  const { code, message } = parsed.error;
  if (typeof code !== 'string' && typeof message !== 'string') return null;
  return {
    code: typeof code === 'string' && code.length > 0 ? code : 'UNKNOWN_ERROR',
    message: typeof message === 'string' ? message : 'Request failed',
  };
}

function defaultErrorCode(status: number): string {
  switch (status) {
    case 400:
      return 'BAD_REQUEST';
    case 401:
      return 'UNAUTHORIZED';
    case 403:
      return 'FORBIDDEN';
    case 404:
      return 'NOT_FOUND';
    case 409:
      return 'CONFLICT';
    case 429:
      return 'TOO_MANY_REQUESTS';
    default:
      return status >= 500 ? 'INTERNAL_SERVER_ERROR' : 'HTTP_ERROR';
  }
}

/** Parse Retry-After (delta-seconds or HTTP-date) into a bounded number of seconds. */
export function parseRetryAfter(value: string | null): number | null {
  if (!value) return null;
  const trimmed = value.trim();
  if (trimmed.length === 0) return null;
  if (/^\d+$/.test(trimmed)) {
    const secs = Number.parseInt(trimmed, 10);
    return Number.isFinite(secs) ? Math.min(Math.max(secs, 0), MAX_RETRY_AFTER_SECS) : null;
  }
  const dateMs = Date.parse(trimmed);
  if (Number.isNaN(dateMs)) return null;
  const secs = Math.ceil((dateMs - Date.now()) / 1000);
  return Math.min(Math.max(secs, 0), MAX_RETRY_AFTER_SECS);
}

function buildUrl(path: string): string {
  if (path.startsWith('http://') || path.startsWith('https://')) return path;
  return `${API_BASE_URL}${path.startsWith('/') ? path : `/${path}`}`;
}

/**
 * Typed JSON request helper.
 *
 * - Sends `Accept: application/json`; adds `Content-Type: application/json` when a body is given.
 * - Adds `Authorization: Bearer <accessToken>` when `accessToken` is provided.
 * - Resolves `undefined` for 204 / empty bodies; parses JSON otherwise.
 * - Throws {@link ApiError} for non-2xx responses, timeouts, network failures and malformed JSON.
 * - Re-throws caller aborts unchanged so callers can ignore them deliberately.
 */
export async function apiRequest<T>(path: string, options: ApiRequestOptions = {}): Promise<T> {
  const url = buildUrl(path);
  const { method = 'GET', body, accessToken, signal, timeoutMs = DEFAULT_TIMEOUT_MS, headers: extraHeaders } = options;

  const controller = new AbortController();
  let timedOut = false;
  const timer = setTimeout(() => {
    timedOut = true;
    controller.abort();
  }, timeoutMs);
  const onCallerAbort = () => controller.abort();

  if (signal) {
    if (signal.aborted) {
      controller.abort();
    } else {
      signal.addEventListener('abort', onCallerAbort, { once: true });
    }
  }

  const headers: Record<string, string> = { Accept: 'application/json', ...extraHeaders };
  if (body !== undefined) headers['Content-Type'] = 'application/json';
  if (accessToken) headers.Authorization = `Bearer ${accessToken}`;

  let response: Response;
  let rawText: string | null = null;
  try {
    try {
      response = await fetch(url, {
        method,
        headers,
        body: body === undefined ? undefined : JSON.stringify(body),
        signal: controller.signal,
        // Hosted web cookie mode sends the HttpOnly refresh cookie on every API
        // call (login/refresh/logout + authed routes). Other modes keep the fetch
        // default (same-origin) and use the body/Authorization token flow.
        credentials: usesWebCookieSessions() ? 'include' : 'same-origin',
      });
    } catch (error) {
      if (signal?.aborted) {
        // Never swallow caller-initiated aborts.
        throw signal.reason ?? new DOMException('The operation was aborted.', 'AbortError');
      }
      if (timedOut) {
        throw new ApiError(`Request timed out after ${Math.round(timeoutMs / 1000)}s while contacting ${API_BASE_URL}`, {
          kind: 'timeout',
          url,
        });
      }
      const detail = error instanceof Error && error.message ? ` (${error.message})` : '';
      throw new ApiError(`Network request failed — the backend may be offline or blocked by CORS${detail}`, {
        kind: 'network',
        url,
      });
    }

    if (response.status !== 204) {
      try {
        rawText = await response.text();
      } catch (error) {
        if (signal?.aborted) {
          throw signal.reason ?? new DOMException('The operation was aborted.', 'AbortError');
        }
        if (timedOut) {
          throw new ApiError(`Request timed out after ${Math.round(timeoutMs / 1000)}s while contacting ${API_BASE_URL}`, {
            kind: 'timeout',
            url,
          });
        }
        throw new ApiError('Could not read the response from the backend', { kind: 'network', url });
      }
    }
  } finally {
    clearTimeout(timer);
    signal?.removeEventListener('abort', onCallerAbort);
  }

  if (response.status === 204) {
    return undefined as T;
  }

  const text = rawText ?? '';

  if (!response.ok) {
    const envelope = parseErrorEnvelope(text);
    const retryAfterSecs = response.status === 429 ? parseRetryAfter(response.headers.get('Retry-After')) : null;
    throw new ApiError(envelope?.message ?? `Request failed with HTTP ${response.status}`, {
      status: response.status,
      code: envelope?.code ?? defaultErrorCode(response.status),
      retryAfterSecs,
      kind: 'http',
      url,
    });
  }

  if (text.trim().length === 0) {
    return undefined as T;
  }

  try {
    return JSON.parse(text) as T;
  } catch {
    throw new ApiError('Backend returned a response that was not valid JSON', {
      kind: 'parse',
      status: response.status,
      url,
    });
  }
}

function isHealthResponse(value: unknown): value is HealthResponse {
  if (!isRecord(value)) return false;
  return (
    typeof value.application === 'string' && typeof value.status === 'string' && typeof value.version === 'string'
  );
}

/**
 * Fetch backend health from `GET {API_BASE_URL}/healthz`.
 * Rejects with an {@link ApiError} on timeout, network failure, non-2xx or malformed payload.
 */
export async function getHealth(timeoutMs: number = HEALTH_TIMEOUT_MS): Promise<HealthResponse> {
  const payload = await apiRequest<unknown>('/healthz', { timeoutMs });
  if (!isHealthResponse(payload)) {
    throw new ApiError('Backend returned an unexpected health payload', {
      kind: 'parse',
      url: `${API_BASE_URL}/healthz`,
    });
  }
  return payload;
}
