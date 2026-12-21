// Typed Phase 2 API: communities, members/roles and channels.
// All endpoints require a Bearer access token; requests go through
// `authedRequest` so a 401 transparently performs the single-flight refresh and
// one retry (and signs out via the auth provider when the refresh is rejected).
// Responses are validated with runtime guards instead of blind casts.

import { API_BASE_URL, ApiError } from './api';
import { parsePublicUser, type PublicUser } from './auth-api';
import { authedRequest } from '../features/auth/session';

export type Role = 'owner' | 'admin' | 'member';
export type ChannelKind = 'text' | 'voice';

export interface Community {
  id: string;
  name: string;
  description: string | null;
  icon_url: string | null;
  owner_id: string;
  /** Non-null only when `role` is `owner` or `admin`. */
  invite_code: string | null;
  role: Role;
  created_at: string;
}

export interface CommunityMember {
  user: PublicUser;
  role: Role;
  joined_at: string;
}

export interface Channel {
  id: string;
  community_id: string;
  name: string;
  topic: string | null;
  kind: ChannelKind;
  position: number;
  created_at: string;
}

export interface CreateCommunityInput {
  name: string;
  description?: string;
  icon_url?: string;
}

/** PATCH /v1/communities/{id}: omitted fields unchanged; explicit null clears description/icon_url. */
export interface UpdateCommunityPatch {
  name?: string;
  description?: string | null;
  icon_url?: string | null;
}

export interface CreateChannelInput {
  name: string;
  kind: ChannelKind;
  topic?: string;
  position?: number;
}

/** PATCH /v1/channels/{id}: omitted fields unchanged; explicit null clears topic. */
export interface UpdateChannelPatch {
  name?: string;
  topic?: string | null;
  position?: number;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

export function isRole(value: unknown): value is Role {
  return value === 'owner' || value === 'admin' || value === 'member';
}

export function isChannelKind(value: unknown): value is ChannelKind {
  return value === 'text' || value === 'voice';
}

function parseNullableString(value: unknown): string | null | undefined {
  if (value === null || value === undefined) return null;
  return typeof value === 'string' ? value : undefined;
}

export function parseCommunity(value: unknown): Community | null {
  if (!isRecord(value)) return null;
  const { id, name, description, icon_url, owner_id, invite_code, role, created_at } = value;
  if (typeof id !== 'string' && typeof id !== 'number') return null;
  if (typeof name !== 'string' || typeof owner_id !== 'string') return null;
  if (!isRole(role) || typeof created_at !== 'string') return null;
  const parsedDescription = parseNullableString(description);
  const parsedIconUrl = parseNullableString(icon_url);
  const parsedInviteCode = parseNullableString(invite_code);
  if (parsedDescription === undefined || parsedIconUrl === undefined || parsedInviteCode === undefined) return null;
  return {
    id: String(id),
    name,
    description: parsedDescription,
    icon_url: parsedIconUrl,
    owner_id,
    invite_code: parsedInviteCode,
    role,
    created_at,
  };
}

export function parseCommunityMember(value: unknown): CommunityMember | null {
  if (!isRecord(value)) return null;
  const user = parsePublicUser(value.user);
  if (!user || !isRole(value.role) || typeof value.joined_at !== 'string') return null;
  return { user, role: value.role, joined_at: value.joined_at };
}

export function parseChannel(value: unknown): Channel | null {
  if (!isRecord(value)) return null;
  const { id, community_id, name, topic, kind, position, created_at } = value;
  if (typeof id !== 'string' || typeof community_id !== 'string' || typeof name !== 'string') return null;
  if (!isChannelKind(kind) || typeof position !== 'number' || !Number.isFinite(position)) return null;
  if (typeof created_at !== 'string') return null;
  const parsedTopic = parseNullableString(topic);
  if (parsedTopic === undefined) return null;
  return {
    id,
    community_id,
    name,
    topic: parsedTopic,
    kind,
    position,
    created_at,
  };
}

function parseEnvelope<T>(payload: unknown, key: string, parser: (value: unknown) => T | null, url: string): T {
  if (isRecord(payload)) {
    const parsed = parser(payload[key]);
    if (parsed) return parsed;
  }
  throw new ApiError('Backend returned an unexpected payload', { kind: 'parse', url });
}

function parseList<T>(payload: unknown, key: string, parser: (value: unknown) => T | null, url: string): T[] {
  if (isRecord(payload) && Array.isArray(payload[key])) {
    const items: T[] = [];
    for (const raw of payload[key] as unknown[]) {
      const parsed = parser(raw);
      if (!parsed) throw new ApiError('Backend returned an unexpected payload', { kind: 'parse', url });
      items.push(parsed);
    }
    return items;
  }
  throw new ApiError('Backend returned an unexpected payload', { kind: 'parse', url });
}

const BASE = `${API_BASE_URL}/v1`;

function communityUrl(path: string): string {
  return `${BASE}${path}`;
}

// ---------- Communities ----------

export async function listCommunities(signal?: AbortSignal): Promise<Community[]> {
  const payload = await authedRequest<unknown>('/v1/communities', { signal });
  return parseList(payload, 'communities', parseCommunity, communityUrl('/communities'));
}

export async function createCommunity(input: CreateCommunityInput): Promise<Community> {
  const payload = await authedRequest<unknown>('/v1/communities', { method: 'POST', body: input });
  return parseEnvelope(payload, 'community', parseCommunity, communityUrl('/communities'));
}

export async function getCommunity(communityId: string, signal?: AbortSignal): Promise<Community> {
  const path = `/v1/communities/${encodeURIComponent(communityId)}`;
  const payload = await authedRequest<unknown>(path, { signal });
  return parseEnvelope(payload, 'community', parseCommunity, communityUrl(path));
}

export async function updateCommunity(communityId: string, patch: UpdateCommunityPatch): Promise<Community> {
  const path = `/v1/communities/${encodeURIComponent(communityId)}`;
  const payload = await authedRequest<unknown>(path, { method: 'PATCH', body: patch });
  return parseEnvelope(payload, 'community', parseCommunity, communityUrl(path));
}

export async function deleteCommunity(communityId: string): Promise<void> {
  await authedRequest<void>(`/v1/communities/${encodeURIComponent(communityId)}`, { method: 'DELETE' });
}

export async function joinCommunity(inviteCode: string): Promise<Community> {
  const payload = await authedRequest<unknown>('/v1/communities/join', {
    method: 'POST',
    body: { invite_code: inviteCode },
  });
  return parseEnvelope(payload, 'community', parseCommunity, communityUrl('/communities/join'));
}

export async function rotateInviteCode(communityId: string): Promise<Community> {
  const path = `/v1/communities/${encodeURIComponent(communityId)}/invite/rotate`;
  const payload = await authedRequest<unknown>(path, { method: 'POST' });
  return parseEnvelope(payload, 'community', parseCommunity, communityUrl(path));
}

// ---------- Members & roles ----------

export async function listMembers(communityId: string, signal?: AbortSignal): Promise<CommunityMember[]> {
  const path = `/v1/communities/${encodeURIComponent(communityId)}/members`;
  const payload = await authedRequest<unknown>(path, { signal });
  return parseList(payload, 'members', parseCommunityMember, communityUrl(path));
}

export async function updateMemberRole(communityId: string, userId: string, role: Role): Promise<CommunityMember> {
  const path = `/v1/communities/${encodeURIComponent(communityId)}/members/${encodeURIComponent(userId)}`;
  const payload = await authedRequest<unknown>(path, { method: 'PATCH', body: { role } });
  return parseEnvelope(payload, 'member', parseCommunityMember, communityUrl(path));
}

export async function removeMember(communityId: string, userId: string): Promise<void> {
  const path = `/v1/communities/${encodeURIComponent(communityId)}/members/${encodeURIComponent(userId)}`;
  await authedRequest<void>(path, { method: 'DELETE' });
}

// ---------- Channels ----------

export async function listChannels(communityId: string, signal?: AbortSignal): Promise<Channel[]> {
  const path = `/v1/communities/${encodeURIComponent(communityId)}/channels`;
  const payload = await authedRequest<unknown>(path, { signal });
  return parseList(payload, 'channels', parseChannel, communityUrl(path));
}

export async function createChannel(communityId: string, input: CreateChannelInput): Promise<Channel> {
  const path = `/v1/communities/${encodeURIComponent(communityId)}/channels`;
  const payload = await authedRequest<unknown>(path, { method: 'POST', body: input });
  return parseEnvelope(payload, 'channel', parseChannel, communityUrl(path));
}

export async function updateChannel(channelId: string, patch: UpdateChannelPatch): Promise<Channel> {
  const path = `/v1/channels/${encodeURIComponent(channelId)}`;
  const payload = await authedRequest<unknown>(path, { method: 'PATCH', body: patch });
  return parseEnvelope(payload, 'channel', parseChannel, communityUrl(path));
}

export async function deleteChannel(channelId: string): Promise<void> {
  await authedRequest<void>(`/v1/channels/${encodeURIComponent(channelId)}`, { method: 'DELETE' });
}
