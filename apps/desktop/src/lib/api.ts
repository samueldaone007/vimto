// Minimal HTTP client for the Vimto backend.
// The frontend only talks to the backend through its public HTTP/WS APIs;
// it must never depend on backend internals.

export const API_BASE_URL = (import.meta.env.VITE_API_URL ?? 'http://127.0.0.1:8080').replace(/\/+$/, '');

export interface HealthResponse {
  application: string;
  status: string;
  version: string;
}

/** Error thrown by API helpers, carrying the request URL that failed. */
export class ApiError extends Error {
  readonly url: string;

  constructor(message: string, url: string) {
    super(message);
    this.name = 'ApiError';
    this.url = url;
  }
}

const DEFAULT_TIMEOUT_MS = 5000;

/** AbortSignal.timeout where available, with a manual AbortController fallback. */
function createTimeoutSignal(timeoutMs: number): AbortSignal {
  if (typeof AbortSignal !== 'undefined' && typeof AbortSignal.timeout === 'function') {
    return AbortSignal.timeout(timeoutMs);
  }
  const controller = new AbortController();
  setTimeout(() => controller.abort(), timeoutMs);
  return controller.signal;
}

function isHealthResponse(value: unknown): value is HealthResponse {
  if (typeof value !== 'object' || value === null) {
    return false;
  }
  const record = value as Record<string, unknown>;
  return (
    typeof record.application === 'string' &&
    typeof record.status === 'string' &&
    typeof record.version === 'string'
  );
}

function describeFetchError(error: unknown, timeoutMs: number): string {
  if (error instanceof DOMException && (error.name === 'AbortError' || error.name === 'TimeoutError')) {
    return `Request timed out after ${Math.round(timeoutMs / 1000)}s`;
  }
  if (error instanceof TypeError) {
    return 'Network request failed — the backend may be offline or blocked by CORS';
  }
  if (error instanceof Error && error.message) {
    return error.message;
  }
  return 'Unknown network error';
}

/**
 * Fetch backend health from `GET {API_BASE_URL}/healthz`.
 * Rejects with an {@link ApiError} on timeout, network failure, non-2xx or malformed payload.
 */
export async function getHealth(timeoutMs: number = DEFAULT_TIMEOUT_MS): Promise<HealthResponse> {
  const url = `${API_BASE_URL}/healthz`;

  let response: Response;
  try {
    response = await fetch(url, {
      method: 'GET',
      headers: { Accept: 'application/json' },
      signal: createTimeoutSignal(timeoutMs),
    });
  } catch (error) {
    throw new ApiError(describeFetchError(error, timeoutMs), url);
  }

  if (!response.ok) {
    throw new ApiError(`Backend responded with HTTP ${response.status}`, url);
  }

  let payload: unknown;
  try {
    payload = await response.json();
  } catch {
    throw new ApiError('Backend returned a response that was not valid JSON', url);
  }

  if (!isHealthResponse(payload)) {
    throw new ApiError('Backend returned an unexpected health payload', url);
  }

  return payload;
}
