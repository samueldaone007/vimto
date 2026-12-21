// Typed Phase 5 social API: friends, friend requests, blocks and user search.
// All calls go through `authedRequest` (Bearer + single-flight 401 refresh) and
// payloads are validated with light runtime guards.

import { API_BASE_URL, ApiError } from './api';
import { parsePublicUser, type PublicUser } from './auth-api';
import { authedRequest } from '../features/auth/session';

export interface FriendRequest {
  id: string;
  /** Requester. */
  from: PublicUser;
  /** Recipient. */
  to: PublicUser;
  created_at: string;
}

export interface Friendship {
  id: string;
  user_a: string;
  user_b: string;
  requested_by: string;
  status: string;
  created_at: string;
  updated_at: string;
}

export interface FriendRequests {
  incoming: FriendRequest[];
  outgoing: FriendRequest[];
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

export function parseFriendRequest(value: unknown): FriendRequest | null {
  if (!isRecord(value)) return null;
  if (typeof value.id !== 'string' || typeof value.created_at !== 'string') return null;
  const from = parsePublicUser(value.from);
  const to = parsePublicUser(value.to);
  if (!from || !to) return null;
  return { id: value.id, from, to, created_at: value.created_at };
}

export function parseFriendship(value: unknown): Friendship | null {
  if (!isRecord(value)) return null;
  const { id, user_a, user_b, requested_by, status, created_at, updated_at } = value;
  if (
    typeof id !== 'string' ||
    typeof user_a !== 'string' ||
    typeof user_b !== 'string' ||
    typeof requested_by !== 'string' ||
    typeof status !== 'string' ||
    typeof created_at !== 'string' ||
    typeof updated_at !== 'string'
  ) {
    return null;
  }
  return { id, user_a, user_b, requested_by, status, created_at, updated_at };
}

function parseUserList(payload: unknown, key: string, url: string): PublicUser[] {
  if (isRecord(payload) && Array.isArray(payload[key])) {
    const users: PublicUser[] = [];
    for (const raw of payload[key] as unknown[]) {
      const parsed = parsePublicUser(raw);
      if (!parsed) throw new ApiError('Backend returned an unexpected user payload', { kind: 'parse', url });
      users.push(parsed);
    }
    return users;
  }
  throw new ApiError('Backend returned an unexpected payload', { kind: 'parse', url });
}

function parseRequestEnvelope(payload: unknown, url: string): FriendRequest {
  if (isRecord(payload)) {
    const request = parseFriendRequest(payload.request);
    if (request) return request;
  }
  throw new ApiError('Backend returned an unexpected friend request payload', { kind: 'parse', url });
}

function parseFriendEnvelope(payload: unknown, url: string): PublicUser {
  if (isRecord(payload)) {
    const friend = parsePublicUser(payload.friend);
    if (friend) return friend;
  }
  throw new ApiError('Backend returned an unexpected friend payload', { kind: 'parse', url });
}

function parseFriendRequests(payload: unknown, url: string): FriendRequests {
  if (isRecord(payload) && Array.isArray(payload.incoming) && Array.isArray(payload.outgoing)) {
    const parseList = (rawList: unknown[]): FriendRequest[] => {
      const list: FriendRequest[] = [];
      for (const raw of rawList) {
        const parsed = parseFriendRequest(raw);
        if (!parsed) throw new ApiError('Backend returned an unexpected friend request payload', { kind: 'parse', url });
        list.push(parsed);
      }
      return list;
    };
    return { incoming: parseList(payload.incoming as unknown[]), outgoing: parseList(payload.outgoing as unknown[]) };
  }
  throw new ApiError('Backend returned an unexpected friend request list payload', { kind: 'parse', url });
}

const BASE = `${API_BASE_URL}/v1`;

/** GET /v1/friends → accepted friends (username ASC). */
export async function listFriends(signal?: AbortSignal): Promise<PublicUser[]> {
  const payload = await authedRequest<unknown>('/v1/friends', { signal });
  return parseUserList(payload, 'friends', `${BASE}/friends`);
}

/** GET /v1/friends/requests → pending incoming + outgoing. */
export async function listFriendRequests(signal?: AbortSignal): Promise<FriendRequests> {
  const payload = await authedRequest<unknown>('/v1/friends/requests', { signal });
  return parseFriendRequests(payload, `${BASE}/friends/requests`);
}

/** POST /v1/friends/requests { user_id } → 201 { request }. */
export async function sendFriendRequest(userId: string): Promise<FriendRequest> {
  const payload = await authedRequest<unknown>('/v1/friends/requests', {
    method: 'POST',
    body: { user_id: userId },
  });
  return parseRequestEnvelope(payload, `${BASE}/friends/requests`);
}

/** POST /v1/friends/requests/{id}/accept → 200 { friend }. */
export async function acceptFriendRequest(requestId: string): Promise<PublicUser> {
  const path = `/v1/friends/requests/${encodeURIComponent(requestId)}/accept`;
  const payload = await authedRequest<unknown>(path, { method: 'POST' });
  return parseFriendEnvelope(payload, `${BASE}${path}`);
}

/** POST /v1/friends/requests/{id}/decline → 204. */
export async function declineFriendRequest(requestId: string): Promise<void> {
  await authedRequest<void>(`/v1/friends/requests/${encodeURIComponent(requestId)}/decline`, { method: 'POST' });
}

/** DELETE /v1/friends/{user_id} → 204. */
export async function removeFriend(userId: string): Promise<void> {
  await authedRequest<void>(`/v1/friends/${encodeURIComponent(userId)}`, { method: 'DELETE' });
}

/** PUT /v1/blocks/{user_id} → 204 (also removes any friendship/request row). */
export async function blockUser(userId: string): Promise<void> {
  await authedRequest<void>(`/v1/blocks/${encodeURIComponent(userId)}`, { method: 'PUT' });
}

/** DELETE /v1/blocks/{user_id} → 204 (does not restore friendship). */
export async function unblockUser(userId: string): Promise<void> {
  await authedRequest<void>(`/v1/blocks/${encodeURIComponent(userId)}`, { method: 'DELETE' });
}

/** GET /v1/blocks → blocked users (username ASC). */
export async function listBlocks(signal?: AbortSignal): Promise<PublicUser[]> {
  const payload = await authedRequest<unknown>('/v1/blocks', { signal });
  return parseUserList(payload, 'blocks', `${BASE}/blocks`);
}

/** GET /v1/users?query=<term> → up to 20 matching users. */
export async function searchUsers(query: string, signal?: AbortSignal): Promise<PublicUser[]> {
  const term = query.trim();
  const path = `/v1/users?query=${encodeURIComponent(term)}`;
  const payload = await authedRequest<unknown>(path, { signal });
  return parseUserList(payload, 'users', `${BASE}/users`);
}
