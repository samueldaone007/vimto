// Phase 3 realtime WebSocket client (browser WebSocket only).
//
// - Obtains a single-use ticket via `POST /v1/auth/ws-ticket` through
//   `authedRequest` (so a 401 triggers the existing single-flight refresh and
//   one retry; a rejected refresh surfaces SESSION_EXPIRED and stops the client
//   while the auth provider returns to Login).
// - Connects to `${ws(s)://API_BASE}/v1/ws?ticket=…`; the ticket is never logged.
// - Reconnects with exponential backoff + jitter (0.5s → 1 → 2 → 4 → 8 → 15s cap)
//   using a fresh ticket on every attempt. The backoff resets once a `ready`
//   frame arrives.
// - A monotonically increasing connection generation guards every async step
//   and handler so stale sockets/ticket fetches can never clobber a newer
//   connection or schedule duplicate reconnects.
// - Parses `{ v: 1, type, payload }` frames tolerantly: unknown types, unknown
//   fields and malformed payloads are ignored without closing the socket.

import { API_BASE_URL, ApiError } from './api';
import { parsePublicUser } from './auth-api';
import { isChannelKind, isRole, parseChannel, parseCommunity, type Channel, type Community, type Role } from './communities-api';
import { parseChannelRead, parseMessage, type ChannelRead, type Message } from './messages-api';
import { parseDirectMessage, type DirectMessage } from './dms-api';
import { parseFriendship, type Friendship } from './friends-api';
import {
  parseVoiceParticipantList,
  parseVoiceStateEntry,
  type VoiceParticipant,
  type VoiceStateEntry,
} from './voice';
import { parseCallEndReason, type CallEndReasonWire } from './calls-api';
import { authedRequest } from '../features/auth/session';

export type RealtimeStatus = 'idle' | 'connecting' | 'connected' | 'reconnecting';

export interface ReadyCommunity {
  community: Community;
  channels: Channel[];
}

export interface ReadySnapshot {
  userId: string;
  communities: ReadyCommunity[];
  onlineUserIds: string[];
  readState: ChannelRead[];
  /** Non-empty voice channels only; ordered channel_id ASC by the server. */
  voiceStates: VoiceStateEntry[];
}

export type RealtimeClientEvent =
  | { type: 'ready'; snapshot: ReadySnapshot }
  | { type: 'presence.updated'; userId: string; status: 'online' | 'offline' }
  | { type: 'channel.created'; channel: Channel }
  | { type: 'channel.updated'; channel: Channel }
  | { type: 'channel.deleted'; id: string; communityId: string }
  | { type: 'community.member.joined'; communityId: string; userId: string; role: Role; joinedAt: string }
  | { type: 'community.member.updated'; communityId: string; userId: string; role: Role }
  | { type: 'community.member.removed'; communityId: string; userId: string }
  | { type: 'community.updated'; communityId: string }
  | { type: 'community.deleted'; communityId: string }
  | { type: 'message.created'; message: Message }
  | { type: 'message.updated'; message: Message }
  | { type: 'message.deleted'; id: string; channelId: string; deletedAt: string }
  | { type: 'typing.started'; channelId: string; userId: string }
  | { type: 'dm.message.created'; message: DirectMessage }
  | { type: 'dm.message.updated'; message: DirectMessage }
  | { type: 'dm.message.deleted'; id: string; conversationId: string; deletedAt: string }
  | { type: 'dm.typing.started'; conversationId: string; userId: string }
  | { type: 'friend.request.created'; id: string; fromUserId: string; toUserId: string; createdAt: string }
  | { type: 'friendship.created'; friendship: Friendship }
  | { type: 'friendship.removed'; userA: string; userB: string }
  | { type: 'voice.state.updated'; channelId: string; participants: VoiceParticipant[] }
  | { type: 'call.ring'; callId: string; callerId: string; calleeId: string; video: boolean }
  | { type: 'call.accepted'; callId: string }
  | { type: 'call.declined'; callId: string }
  | { type: 'call.ended'; callId: string; reason: CallEndReasonWire };

export interface RealtimeClientOptions {
  onState: (status: RealtimeStatus, attempt: number) => void;
  onEvent: (event: RealtimeClientEvent) => void;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isAbortError(error: unknown): boolean {
  return (
    (error instanceof DOMException && error.name === 'AbortError') ||
    (error instanceof Error && error.name === 'AbortError')
  );
}

function isSessionExpiredError(error: unknown): boolean {
  return error instanceof ApiError && error.code === 'SESSION_EXPIRED';
}

function parseTicket(payload: unknown): string | null {
  if (!isRecord(payload)) return null;
  const { ticket, expires_in } = payload;
  if (typeof ticket !== 'string' || ticket.length === 0) return null;
  if (typeof expires_in !== 'number' || !Number.isFinite(expires_in)) return null;
  return ticket;
}

function parseReady(payload: Record<string, unknown>): ReadySnapshot | null {
  const user = parsePublicUser(payload.user);
  if (!user) return null;
  if (!Array.isArray(payload.communities) || !Array.isArray(payload.online_user_ids) || !Array.isArray(payload.read_state)) {
    return null;
  }
  const communities: ReadyCommunity[] = [];
  for (const rawEntry of payload.communities as unknown[]) {
    if (!isRecord(rawEntry)) return null;
    const community = parseCommunity(rawEntry.community);
    if (!community || !Array.isArray(rawEntry.channels)) return null;
    const channels: Channel[] = [];
    for (const rawChannel of rawEntry.channels as unknown[]) {
      const channel = parseChannel(rawChannel);
      if (!channel || !isChannelKind(channel.kind)) return null;
      channels.push(channel);
    }
    communities.push({ community, channels });
  }
  const onlineUserIds: string[] = [];
  for (const rawId of payload.online_user_ids as unknown[]) {
    if (typeof rawId !== 'string') return null;
    onlineUserIds.push(rawId);
  }
  const readState: ChannelRead[] = [];
  for (const rawRead of payload.read_state as unknown[]) {
    const read = parseChannelRead(rawRead);
    if (!read) return null;
    readState.push(read);
  }
  // `voice_states` was added in Phase 6: tolerate older snapshots without it,
  // and tolerate malformed entries by skipping them.
  const voiceStates: VoiceStateEntry[] = [];
  if (payload.voice_states !== undefined) {
    if (!Array.isArray(payload.voice_states)) return null;
    for (const rawState of payload.voice_states as unknown[]) {
      const parsed = parseVoiceStateEntry(rawState);
      if (parsed) voiceStates.push(parsed);
    }
  }
  return { userId: user.id, communities, onlineUserIds, readState, voiceStates };
}

export function parseServerFrame(text: string): RealtimeClientEvent | null {
  let raw: unknown;
  try {
    raw = JSON.parse(text) as unknown;
  } catch {
    return null;
  }
  if (!isRecord(raw) || raw.v !== 1 || typeof raw.type !== 'string' || !isRecord(raw.payload)) return null;
  const payload = raw.payload;
  switch (raw.type) {
    case 'ready': {
      const snapshot = parseReady(payload);
      return snapshot ? { type: 'ready', snapshot } : null;
    }
    case 'presence.updated': {
      const { user_id, status } = payload;
      if (typeof user_id !== 'string' || (status !== 'online' && status !== 'offline')) return null;
      return { type: 'presence.updated', userId: user_id, status };
    }
    case 'channel.created':
    case 'channel.updated': {
      const channel = parseChannel(payload.channel);
      if (!channel) return null;
      return raw.type === 'channel.created'
        ? { type: 'channel.created', channel }
        : { type: 'channel.updated', channel };
    }
    case 'channel.deleted': {
      const { id, community_id } = payload;
      if (typeof id !== 'string' || typeof community_id !== 'string') return null;
      return { type: 'channel.deleted', id, communityId: community_id };
    }
    case 'community.member.joined': {
      const { community_id, user_id, role, joined_at } = payload;
      if (typeof community_id !== 'string' || typeof user_id !== 'string' || !isRole(role) || typeof joined_at !== 'string') {
        return null;
      }
      return { type: 'community.member.joined', communityId: community_id, userId: user_id, role, joinedAt: joined_at };
    }
    case 'community.member.updated': {
      const { community_id, user_id, role } = payload;
      if (typeof community_id !== 'string' || typeof user_id !== 'string' || !isRole(role)) return null;
      return { type: 'community.member.updated', communityId: community_id, userId: user_id, role };
    }
    case 'community.member.removed': {
      const { community_id, user_id } = payload;
      if (typeof community_id !== 'string' || typeof user_id !== 'string') return null;
      return { type: 'community.member.removed', communityId: community_id, userId: user_id };
    }
    case 'community.updated': {
      const { community_id } = payload;
      if (typeof community_id !== 'string') return null;
      return { type: 'community.updated', communityId: community_id };
    }
    case 'community.deleted': {
      const { community_id } = payload;
      if (typeof community_id !== 'string') return null;
      return { type: 'community.deleted', communityId: community_id };
    }
    case 'message.created':
    case 'message.updated': {
      const message = parseMessage(payload.message);
      if (!message) return null;
      return raw.type === 'message.created' ? { type: 'message.created', message } : { type: 'message.updated', message };
    }
    case 'message.deleted': {
      const { id, channel_id, deleted_at } = payload;
      if (typeof id !== 'string' || typeof channel_id !== 'string' || typeof deleted_at !== 'string') return null;
      return { type: 'message.deleted', id, channelId: channel_id, deletedAt: deleted_at };
    }
    case 'typing.started': {
      const { channel_id, user_id } = payload;
      if (typeof channel_id !== 'string' || typeof user_id !== 'string') return null;
      return { type: 'typing.started', channelId: channel_id, userId: user_id };
    }
    case 'dm.message.created':
    case 'dm.message.updated': {
      const message = parseDirectMessage(payload.message);
      if (!message) return null;
      return raw.type === 'dm.message.created'
        ? { type: 'dm.message.created', message }
        : { type: 'dm.message.updated', message };
    }
    case 'dm.message.deleted': {
      const { id, conversation_id, deleted_at } = payload;
      if (typeof id !== 'string' || typeof conversation_id !== 'string' || typeof deleted_at !== 'string') return null;
      return { type: 'dm.message.deleted', id, conversationId: conversation_id, deletedAt: deleted_at };
    }
    case 'dm.typing.started': {
      const { conversation_id, user_id } = payload;
      if (typeof conversation_id !== 'string' || typeof user_id !== 'string') return null;
      return { type: 'dm.typing.started', conversationId: conversation_id, userId: user_id };
    }
    case 'friend.request.created': {
      const { id, from_user_id, to_user_id, created_at } = payload;
      if (
        typeof id !== 'string' ||
        typeof from_user_id !== 'string' ||
        typeof to_user_id !== 'string' ||
        typeof created_at !== 'string'
      ) {
        return null;
      }
      return {
        type: 'friend.request.created',
        id,
        fromUserId: from_user_id,
        toUserId: to_user_id,
        createdAt: created_at,
      };
    }
    case 'friendship.created': {
      const friendship = parseFriendship(payload.friendship);
      if (!friendship) return null;
      return { type: 'friendship.created', friendship };
    }
    case 'friendship.removed': {
      const { user_a, user_b } = payload;
      if (typeof user_a !== 'string' || typeof user_b !== 'string') return null;
      return { type: 'friendship.removed', userA: user_a, userB: user_b };
    }
    case 'voice.state.updated': {
      const { channel_id, participants } = payload;
      if (typeof channel_id !== 'string' || channel_id.length === 0) return null;
      const parsed = parseVoiceParticipantList(participants);
      if (!parsed) return null;
      return { type: 'voice.state.updated', channelId: channel_id, participants: parsed };
    }
    case 'call.ring': {
      const { call_id, caller_id, callee_id, video } = payload;
      if (
        typeof call_id !== 'string' ||
        call_id.length === 0 ||
        typeof caller_id !== 'string' ||
        typeof callee_id !== 'string' ||
        typeof video !== 'boolean'
      ) {
        return null;
      }
      return { type: 'call.ring', callId: call_id, callerId: caller_id, calleeId: callee_id, video };
    }
    case 'call.accepted':
    case 'call.declined': {
      const { call_id } = payload;
      if (typeof call_id !== 'string' || call_id.length === 0) return null;
      return raw.type === 'call.accepted'
        ? { type: 'call.accepted', callId: call_id }
        : { type: 'call.declined', callId: call_id };
    }
    case 'call.ended': {
      const { call_id, reason } = payload;
      if (typeof call_id !== 'string' || call_id.length === 0) return null;
      const parsedReason = parseCallEndReason(reason);
      if (!parsedReason) return null;
      return { type: 'call.ended', callId: call_id, reason: parsedReason };
    }
    default:
      // Unknown/future event types are ignored.
      return null;
  }
}

function buildWsUrl(ticket: string): string {
  const wsBase = API_BASE_URL.replace(/^http(s?):\/\//i, (_match, secure: string) => `ws${secure}://`);
  return `${wsBase}/v1/ws?ticket=${encodeURIComponent(ticket)}`;
}

const MAX_BACKOFF_MS = 15_000;
const READY_TIMEOUT_MS = 10_000;

export class RealtimeClient {
  private readonly options: RealtimeClientOptions;
  private disposed = true;
  private status: RealtimeStatus = 'idle';
  private attempt = 0;
  private generation = 0;
  private socket: WebSocket | null = null;
  private ticketAbort: AbortController | null = null;
  private retryTimer: number | null = null;
  private readyTimer: number | null = null;
  private gotReady = false;

  constructor(options: RealtimeClientOptions) {
    this.options = options;
  }

  start(): void {
    if (!this.disposed) return;
    this.disposed = false;
    this.attempt = 0;
    this.setState('connecting', 0);
    void this.connectAttempt(false);
  }

  stop(): void {
    if (this.disposed && this.status === 'idle') return;
    this.disposed = true;
    this.generation += 1;
    this.clearRetryTimer();
    this.clearReadyTimer();
    this.ticketAbort?.abort();
    this.ticketAbort = null;
    const socket = this.socket;
    this.socket = null;
    this.gotReady = false;
    if (socket) {
      socket.onmessage = null;
      socket.onclose = null;
      socket.onerror = null;
      try {
        socket.close();
      } catch {
        /* already closed */
      }
    }
    this.attempt = 0;
    this.setState('idle', 0);
  }

  /** Immediate reconnect (online/visibility events) when waiting on backoff. */
  reconnectNow(): void {
    if (this.disposed || this.status === 'connected' || this.status === 'idle') return;
    if (this.retryTimer === null) return; // an attempt is already in flight
    this.clearRetryTimer();
    this.attempt = 0;
    void this.connectAttempt(true);
  }

  sendTyping(channelId: string): void {
    if (this.disposed || !this.gotReady || this.status !== 'connected') return;
    const socket = this.socket;
    if (!socket || socket.readyState !== WebSocket.OPEN) return;
    try {
      socket.send(JSON.stringify({ v: 1, type: 'typing.start', payload: { channel_id: channelId } }));
    } catch {
      /* best-effort; never throw into the composer */
    }
  }

  sendDmTyping(conversationId: string): void {
    if (this.disposed || !this.gotReady || this.status !== 'connected') return;
    const socket = this.socket;
    if (!socket || socket.readyState !== WebSocket.OPEN) return;
    try {
      socket.send(JSON.stringify({ v: 1, type: 'dm.typing.start', payload: { conversation_id: conversationId } }));
    } catch {
      /* best-effort; never throw into the DM composer */
    }
  }

  private setState(status: RealtimeStatus, attempt: number): void {
    if (this.status === status && this.attempt === attempt) return;
    this.status = status;
    this.attempt = attempt;
    this.options.onState(status, attempt);
  }

  private clearRetryTimer(): void {
    if (this.retryTimer !== null) {
      window.clearTimeout(this.retryTimer);
      this.retryTimer = null;
    }
  }

  private clearReadyTimer(): void {
    if (this.readyTimer !== null) {
      window.clearTimeout(this.readyTimer);
      this.readyTimer = null;
    }
  }

  private async connectAttempt(isReconnect: boolean): Promise<void> {
    if (this.disposed) return;
    const gen = ++this.generation;
    this.clearRetryTimer();
    this.clearReadyTimer();
    this.ticketAbort?.abort();
    const controller = new AbortController();
    this.ticketAbort = controller;
    this.gotReady = false;
    this.setState(isReconnect ? 'reconnecting' : 'connecting', this.attempt);

    let ticket: string;
    try {
      const payload = await authedRequest<unknown>('/v1/auth/ws-ticket', { method: 'POST', signal: controller.signal });
      if (gen !== this.generation || this.disposed) return;
      const parsed = parseTicket(payload);
      if (!parsed) {
        this.scheduleReconnect(gen);
        return;
      }
      ticket = parsed;
    } catch (error) {
      if (gen !== this.generation || this.disposed) return;
      if (isAbortError(error)) return;
      if (isSessionExpiredError(error)) {
        this.stop();
        return;
      }
      const retryAfterSecs = error instanceof ApiError && error.status === 429 ? error.retryAfterSecs : null;
      const explicitDelay =
        retryAfterSecs !== null && retryAfterSecs > 0 ? Math.min(Math.max(retryAfterSecs, 1), 60) * 1000 : undefined;
      this.scheduleReconnect(gen, explicitDelay);
      return;
    }
    if (gen !== this.generation || this.disposed) return;

    let socket: WebSocket;
    try {
      socket = new WebSocket(buildWsUrl(ticket));
    } catch {
      this.scheduleReconnect(gen);
      return;
    }
    this.socket = socket;

    this.readyTimer = window.setTimeout(() => {
      if (gen !== this.generation || this.disposed) return;
      try {
        socket.close();
      } catch {
        /* ignore */
      }
    }, READY_TIMEOUT_MS);

    socket.onmessage = (messageEvent: MessageEvent) => {
      if (gen !== this.generation || this.disposed) return;
      if (typeof messageEvent.data !== 'string') return;
      const parsed = parseServerFrame(messageEvent.data);
      if (!parsed) return;
      if (parsed.type === 'ready') {
        this.clearReadyTimer();
        this.gotReady = true;
        this.attempt = 0;
        this.setState('connected', 0);
        this.options.onEvent(parsed);
        return;
      }
      // The protocol guarantees `ready` first; ignore anything before it.
      if (!this.gotReady) return;
      this.options.onEvent(parsed);
    };
    socket.onclose = () => {
      if (gen !== this.generation || this.disposed) return;
      if (this.socket !== socket) return;
      this.socket = null;
      this.clearReadyTimer();
      this.gotReady = false;
      this.scheduleReconnect(gen);
    };
    socket.onerror = () => {
      /* the close event that follows handles reconnection */
    };
  }

  private scheduleReconnect(gen: number, explicitDelayMs?: number): void {
    if (this.disposed || gen !== this.generation) return;
    this.clearRetryTimer();
    this.attempt += 1;
    const exponent = Math.min(this.attempt - 1, 5);
    const base = Math.min(MAX_BACKOFF_MS, 500 * 2 ** exponent);
    const jittered = Math.round(base * (0.7 + Math.random() * 0.6));
    const delay =
      explicitDelayMs !== undefined ? explicitDelayMs : Math.min(MAX_BACKOFF_MS, Math.max(250, jittered));
    this.setState('reconnecting', this.attempt);
    this.retryTimer = window.setTimeout(() => {
      this.retryTimer = null;
      if (gen !== this.generation || this.disposed) return;
      void this.connectAttempt(true);
    }, delay);
  }
}
