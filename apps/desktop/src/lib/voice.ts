// Phase 6 voice signalling API + wire types.
//
// - `POST /v1/channels/{id}/voice/join` returns a short-lived LiveKit URL and
//   access token (mic-only publish grants). The token is never logged or
//   persisted; callers hand it straight to `Room.connect` and drop it.
// - `GET /v1/channels/{id}/voice/participants` returns the server's in-memory
//   participant snapshot (fed by LiveKit webhooks).
// - Wire types are shared with the realtime parser (`voice.state.updated`,
//   `ready.voice_states`).

import { API_BASE_URL, ApiError } from './api';
import { authedRequest } from '../features/auth/session';

export interface VoiceParticipant {
  identity: string;
  user_id: string | null;
  name: string | null;
  joined_at: string;
}

export interface VoiceStateEntry {
  channel_id: string;
  participants: VoiceParticipant[];
}

export interface VoiceJoinResponse {
  url: string;
  token: string;
  room_name: string;
  expires_at: string;
  expires_in: number;
}

const UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

export function looksLikeUuid(value: string): boolean {
  return UUID_RE.test(value);
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

export function parseVoiceParticipant(value: unknown): VoiceParticipant | null {
  if (!isRecord(value)) return null;
  const { identity, user_id, name, joined_at } = value;
  if (typeof identity !== 'string' || identity.length === 0) return null;
  if (typeof joined_at !== 'string') return null;
  if (user_id !== null && user_id !== undefined && typeof user_id !== 'string') return null;
  if (name !== null && name !== undefined && typeof name !== 'string') return null;
  return {
    identity,
    user_id: typeof user_id === 'string' ? user_id : null,
    name: typeof name === 'string' ? name : null,
    joined_at,
  };
}

export function parseVoiceParticipantList(value: unknown): VoiceParticipant[] | null {
  if (!Array.isArray(value)) return null;
  const list: VoiceParticipant[] = [];
  for (const raw of value as unknown[]) {
    const parsed = parseVoiceParticipant(raw);
    if (!parsed) return null;
    list.push(parsed);
  }
  return list;
}

export function parseVoiceStateEntry(value: unknown): VoiceStateEntry | null {
  if (!isRecord(value)) return null;
  const { channel_id, participants } = value;
  if (typeof channel_id !== 'string' || channel_id.length === 0) return null;
  const parsed = parseVoiceParticipantList(participants);
  if (!parsed) return null;
  return { channel_id, participants: parsed };
}

export function parseVoiceJoinResponse(value: unknown, url: string): VoiceJoinResponse {
  if (isRecord(value)) {
    const { url: wsUrl, token, room_name, expires_at, expires_in } = value;
    if (
      typeof wsUrl === 'string' &&
      wsUrl.length > 0 &&
      typeof token === 'string' &&
      token.length > 0 &&
      typeof room_name === 'string' &&
      typeof expires_at === 'string' &&
      typeof expires_in === 'number' &&
      Number.isFinite(expires_in)
    ) {
      return { url: wsUrl, token, room_name, expires_at, expires_in };
    }
  }
  throw new ApiError('Backend returned an unexpected voice join payload', { kind: 'parse', url });
}

function apiUrl(path: string): string {
  return `${API_BASE_URL}/v1${path}`;
}

/** Request a LiveKit join token for a voice channel. Token is never logged. */
export async function joinVoiceChannel(channelId: string, signal?: AbortSignal): Promise<VoiceJoinResponse> {
  const path = `/channels/${encodeURIComponent(channelId)}/voice/join`;
  const payload = await authedRequest<unknown>(`/v1${path}`, { method: 'POST', signal });
  return parseVoiceJoinResponse(payload, apiUrl(path));
}

/** Server-side in-memory voice participants for a channel (may lag webhooks). */
export async function listVoiceParticipants(channelId: string, signal?: AbortSignal): Promise<VoiceParticipant[]> {
  const path = `/channels/${encodeURIComponent(channelId)}/voice/participants`;
  const payload = await authedRequest<unknown>(`/v1${path}`, { method: 'GET', signal });
  const url = apiUrl(path);
  if (isRecord(payload) && Array.isArray(payload.participants)) {
    const list: VoiceParticipant[] = [];
    for (const raw of payload.participants as unknown[]) {
      const parsed = parseVoiceParticipant(raw);
      if (!parsed) throw new ApiError('Backend returned an unexpected voice participant payload', { kind: 'parse', url });
      list.push(parsed);
    }
    return list;
  }
  throw new ApiError('Backend returned an unexpected voice participants payload', { kind: 'parse', url });
}

/** Stable participant ordering: joined_at ASC, then identity ASC. */
export function sortVoiceParticipants(list: VoiceParticipant[]): VoiceParticipant[] {
  return [...list].sort((a, b) => {
    const joined = a.joined_at.localeCompare(b.joined_at);
    if (joined !== 0) return joined;
    return a.identity.localeCompare(b.identity);
  });
}

export function voiceParticipantUserId(participant: VoiceParticipant): string | null {
  if (participant.user_id) return participant.user_id;
  return looksLikeUuid(participant.identity) ? participant.identity : null;
}
