// Phase 7 — 1:1 call signalling API + typed guards.
//
// Media tokens are handed straight to the LiveKit Room and never logged or
// persisted. All calls go through `authedRequest` (single-flight refresh on
// 401, one retry) and resolve the frozen response envelopes below.

import { API_BASE_URL, ApiError } from './api';
import { authedRequest } from '../features/auth/session';
import { parseVoiceJoinResponse, type VoiceJoinResponse } from './voice';

export type CallWireState = 'ringing' | 'accepted';

export interface Call {
  id: string;
  caller_id: string;
  callee_id: string;
  video: boolean;
  state: CallWireState;
  created_at: string;
  accepted_at: string | null;
}

/** Same shape as the Phase 6 voice join media payload. */
export type CallMedia = VoiceJoinResponse;

export interface CallResponse {
  call: Call;
  media: CallMedia;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

export function parseCall(value: unknown): Call | null {
  if (!isRecord(value)) return null;
  const { id, caller_id, callee_id, video, state, created_at, accepted_at } = value;
  if (
    typeof id !== 'string' ||
    id.length === 0 ||
    typeof caller_id !== 'string' ||
    typeof callee_id !== 'string' ||
    typeof video !== 'boolean' ||
    (state !== 'ringing' && state !== 'accepted') ||
    typeof created_at !== 'string'
  ) {
    return null;
  }
  if (accepted_at !== null && accepted_at !== undefined && typeof accepted_at !== 'string') return null;
  return {
    id,
    caller_id,
    callee_id,
    video,
    state,
    created_at,
    accepted_at: typeof accepted_at === 'string' ? accepted_at : null,
  };
}

function parseCallResponse(value: unknown, url: string): CallResponse {
  if (isRecord(value)) {
    const call = parseCall(value.call);
    if (call) {
      try {
        const media = parseVoiceJoinResponse(value.media, url);
        return { call, media };
      } catch {
        /* fall through to parse error below */
      }
    }
  }
  throw new ApiError('Backend returned an unexpected call payload', { kind: 'parse', url });
}

function apiUrl(path: string): string {
  return `${API_BASE_URL}/v1${path}`;
}

/** `POST /v1/calls` — start a 1:1 call (video false = mic only, true = mic + camera). */
export async function startCall(calleeId: string, video: boolean, signal?: AbortSignal): Promise<CallResponse> {
  const path = '/calls';
  const payload = await authedRequest<unknown>(`/v1${path}`, {
    method: 'POST',
    body: { callee_id: calleeId, video },
    signal,
  });
  return parseCallResponse(payload, apiUrl(path));
}

/** `POST /v1/calls/{id}/accept` — callee accepts a ringing call and receives their media token. */
export async function acceptCall(callId: string, signal?: AbortSignal): Promise<CallResponse> {
  const path = `/calls/${encodeURIComponent(callId)}/accept`;
  const payload = await authedRequest<unknown>(`/v1${path}`, { method: 'POST', signal });
  return parseCallResponse(payload, apiUrl(path));
}

/** `POST /v1/calls/{id}/decline` — callee declines a ringing call (204). */
export async function declineCall(callId: string, signal?: AbortSignal): Promise<void> {
  await authedRequest<void>(`/v1/calls/${encodeURIComponent(callId)}/decline`, { method: 'POST', signal });
}

/** `POST /v1/calls/{id}/cancel` — caller cancels a ringing call (204). */
export async function cancelCall(callId: string, signal?: AbortSignal): Promise<void> {
  await authedRequest<void>(`/v1/calls/${encodeURIComponent(callId)}/cancel`, { method: 'POST', signal });
}

/** `POST /v1/calls/{id}/end` — either participant ends an accepted call (204). */
export async function endCall(callId: string, signal?: AbortSignal): Promise<void> {
  await authedRequest<void>(`/v1/calls/${encodeURIComponent(callId)}/end`, { method: 'POST', signal });
}

export type CallEndReasonWire = 'declined' | 'cancelled' | 'timeout' | 'ended';

export function parseCallEndReason(value: unknown): CallEndReasonWire | null {
  if (value === 'declined' || value === 'cancelled' || value === 'timeout' || value === 'ended') return value;
  return null;
}
