// Direct messages API (1:1, friends-only) + defensive DTO parsers and error copy.
// All requests go through `authedRequest` (Bearer + single-flight 401 refresh);
// payloads are validated at runtime so malformed responses surface as parse
// errors rather than crashing the UI. No storage APIs are used.

import { API_BASE_URL, ApiError } from './api';
import { parsePublicUser, type PublicUser } from './auth-api';
import { authedRequest } from '../features/auth/session';

export const DM_PAGE_LIMIT = 50;
export const DM_MESSAGE_MAX_CHARS = 4000;

export interface DirectMessage {
  id: string;
  conversation_id: string;
  author_id: string;
  author: PublicUser;
  /** `null` for tombstoned messages. */
  content: string | null;
  created_at: string;
  edited_at: string | null;
  deleted_at: string | null;
}

export interface DirectConversation {
  id: string;
  peer: PublicUser;
  created_at: string;
  last_message_at: string | null;
  last_message: DirectMessage | null;
  last_read_message_id: string | null;
  unread_count: number;
}

export interface DirectRead {
  conversation_id: string;
  last_read_message_id: string;
  updated_at: string;
}

export interface DirectMessagePage {
  /** Newest first, as returned by the server. */
  messages: DirectMessage[];
  next_before: string | null;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function nullableString(value: unknown): string | null | undefined {
  if (value === null || value === undefined) return null;
  return typeof value === 'string' ? value : undefined;
}

const UUID_PATTERN = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/** Loose UUID shape check used for URL seeds (never for auth/authorization). */
export function isDmUuid(value: string): boolean {
  return UUID_PATTERN.test(value);
}

export function parseDirectMessage(value: unknown): DirectMessage | null {
  if (!isRecord(value)) return null;
  const { id, conversation_id, author_id, author, content, created_at, edited_at, deleted_at } = value;
  if (
    typeof id !== 'string' ||
    typeof conversation_id !== 'string' ||
    typeof author_id !== 'string' ||
    typeof created_at !== 'string'
  ) {
    return null;
  }
  const parsedAuthor = parsePublicUser(author);
  if (!parsedAuthor) return null;
  const parsedEdited = nullableString(edited_at);
  const parsedDeleted = nullableString(deleted_at);
  if (parsedEdited === undefined || parsedDeleted === undefined) return null;
  if (content !== null && typeof content !== 'string') return null;
  return {
    id,
    conversation_id,
    author_id,
    author: parsedAuthor,
    content: typeof content === 'string' ? content : null,
    created_at,
    edited_at: parsedEdited,
    deleted_at: parsedDeleted,
  };
}

export function parseDirectConversation(value: unknown): DirectConversation | null {
  if (!isRecord(value)) return null;
  const { id, peer, created_at, last_message_at, last_message, last_read_message_id, unread_count } = value;
  if (typeof id !== 'string' || typeof created_at !== 'string') return null;
  const parsedPeer = parsePublicUser(peer);
  if (!parsedPeer) return null;
  const parsedLastAt = nullableString(last_message_at);
  const parsedLastRead = nullableString(last_read_message_id);
  if (parsedLastAt === undefined || parsedLastRead === undefined) return null;
  if (typeof unread_count !== 'number' || !Number.isFinite(unread_count) || unread_count < 0) return null;
  let parsedLastMessage: DirectMessage | null = null;
  if (last_message !== null && last_message !== undefined) {
    parsedLastMessage = parseDirectMessage(last_message);
    if (!parsedLastMessage) return null;
  }
  return {
    id,
    peer: parsedPeer,
    created_at,
    last_message_at: parsedLastAt,
    last_message: parsedLastMessage,
    last_read_message_id: parsedLastRead,
    unread_count: Math.floor(unread_count),
  };
}

export function parseDirectRead(value: unknown): DirectRead | null {
  if (!isRecord(value)) return null;
  const { conversation_id, last_read_message_id, updated_at } = value;
  if (
    typeof conversation_id !== 'string' ||
    typeof last_read_message_id !== 'string' ||
    typeof updated_at !== 'string'
  ) {
    return null;
  }
  return { conversation_id, last_read_message_id, updated_at };
}

function parseConversationEnvelope(payload: unknown, url: string): DirectConversation {
  if (isRecord(payload)) {
    const conversation = parseDirectConversation(payload.conversation);
    if (conversation) return conversation;
  }
  throw new ApiError('Backend returned an unexpected conversation payload', { kind: 'parse', url });
}

function parseConversationList(payload: unknown, url: string): DirectConversation[] {
  if (isRecord(payload) && Array.isArray(payload.conversations)) {
    const conversations: DirectConversation[] = [];
    for (const raw of payload.conversations as unknown[]) {
      const parsed = parseDirectConversation(raw);
      if (!parsed) throw new ApiError('Backend returned an unexpected conversation payload', { kind: 'parse', url });
      conversations.push(parsed);
    }
    return conversations;
  }
  throw new ApiError('Backend returned an unexpected conversation list payload', { kind: 'parse', url });
}

function parseDirectMessageEnvelope(payload: unknown, url: string): DirectMessage {
  if (isRecord(payload)) {
    const message = parseDirectMessage(payload.message);
    if (message) return message;
  }
  throw new ApiError('Backend returned an unexpected message payload', { kind: 'parse', url });
}

function parseDirectMessagePage(payload: unknown, url: string): DirectMessagePage {
  if (isRecord(payload) && Array.isArray(payload.messages)) {
    const messages: DirectMessage[] = [];
    for (const raw of payload.messages as unknown[]) {
      const parsed = parseDirectMessage(raw);
      if (!parsed) throw new ApiError('Backend returned an unexpected message payload', { kind: 'parse', url });
      messages.push(parsed);
    }
    const rawNext = payload.next_before;
    if (rawNext !== null && rawNext !== undefined && typeof rawNext !== 'string') {
      throw new ApiError('Backend returned an unexpected message list payload', { kind: 'parse', url });
    }
    return { messages, next_before: typeof rawNext === 'string' ? rawNext : null };
  }
  throw new ApiError('Backend returned an unexpected message list payload', { kind: 'parse', url });
}

function parseReadEnvelope(payload: unknown, url: string): DirectRead {
  if (isRecord(payload)) {
    const read = parseDirectRead(payload.read);
    if (read) return read;
  }
  throw new ApiError('Backend returned an unexpected read-state payload', { kind: 'parse', url });
}

const BASE = `${API_BASE_URL}/v1`;

/** GET /v1/dms → sorted recent-activity conversations (including empty ones). */
export async function listDirectConversations(signal?: AbortSignal): Promise<DirectConversation[]> {
  const payload = await authedRequest<unknown>('/v1/dms', { signal });
  return parseConversationList(payload, `${BASE}/dms`);
}

/** POST /v1/dms { user_id } → 201 new / 200 existing `{ conversation }`. */
export async function startDirectConversation(userId: string): Promise<DirectConversation> {
  const payload = await authedRequest<unknown>('/v1/dms', {
    method: 'POST',
    body: { user_id: userId },
  });
  return parseConversationEnvelope(payload, `${BASE}/dms`);
}

export interface ListDirectMessagesOptions {
  before?: string | null;
  limit?: number;
}

/** GET /v1/dms/{conversation_id}/messages?before=&limit= → newest first. */
export async function listDirectMessages(
  conversationId: string,
  options: ListDirectMessagesOptions = {},
  signal?: AbortSignal,
): Promise<DirectMessagePage> {
  const params = new URLSearchParams();
  if (options.before) params.set('before', options.before);
  if (options.limit !== undefined) params.set('limit', String(options.limit));
  const query = params.toString();
  const path = `/v1/dms/${encodeURIComponent(conversationId)}/messages${query ? `?${query}` : ''}`;
  const payload = await authedRequest<unknown>(path, { signal });
  return parseDirectMessagePage(payload, `${BASE}/dms/${encodeURIComponent(conversationId)}/messages`);
}

/** POST /v1/dms/{conversation_id}/messages { content } → 201 `{ message }`. */
export async function sendDirectMessage(conversationId: string, content: string): Promise<DirectMessage> {
  const path = `/v1/dms/${encodeURIComponent(conversationId)}/messages`;
  const payload = await authedRequest<unknown>(path, { method: 'POST', body: { content } });
  return parseDirectMessageEnvelope(payload, `${BASE}${path}`);
}

/** PATCH /v1/dms/messages/{message_id} { content } → 200 `{ message }` (author only). */
export async function editDirectMessage(messageId: string, content: string): Promise<DirectMessage> {
  const path = `/v1/dms/messages/${encodeURIComponent(messageId)}`;
  const payload = await authedRequest<unknown>(path, { method: 'PATCH', body: { content } });
  return parseDirectMessageEnvelope(payload, `${BASE}${path}`);
}

/** DELETE /v1/dms/messages/{message_id} → 200 tombstoned `{ message }` (author only, idempotent). */
export async function deleteDirectMessage(messageId: string): Promise<DirectMessage> {
  const path = `/v1/dms/messages/${encodeURIComponent(messageId)}`;
  const payload = await authedRequest<unknown>(path, { method: 'DELETE' });
  return parseDirectMessageEnvelope(payload, `${BASE}${path}`);
}

/** POST /v1/dms/{conversation_id}/read { last_read_message_id } → 200 `{ read }` (forward-only). */
export async function markDirectRead(conversationId: string, lastReadMessageId: string): Promise<DirectRead> {
  const path = `/v1/dms/${encodeURIComponent(conversationId)}/read`;
  const payload = await authedRequest<unknown>(path, {
    method: 'POST',
    body: { last_read_message_id: lastReadMessageId },
  });
  return parseReadEnvelope(payload, `${BASE}${path}`);
}

// ---------------------------------------------------------------------------
// Error mapping (Modern Cordial copy)
// ---------------------------------------------------------------------------

export interface DmActionErrorCopy {
  tone: 'danger' | 'warning';
  icon: 'wifi-off' | 'triangle-alert' | 'clock';
  message: string;
  cooldownSecs: number | null;
  /** True when the conversation/message is gone and the UI should resync. */
  stale: boolean;
}

export interface DmSendErrorCopy {
  tone: 'danger' | 'warning';
  icon: 'wifi-off' | 'triangle-alert' | 'clock';
  message: string;
  /** Non-null for 429 countdowns (defaults to a short fallback when Retry-After is absent). */
  cooldownSecs: number | null;
  conversationGone: boolean;
}

export interface DmLoadFailureCopy {
  tone: 'error' | 'neutral';
  overline: string;
  title: string;
  body: string;
}

function offlineNow(): boolean {
  return typeof navigator !== 'undefined' && navigator.onLine === false;
}

/** Seconds countdown copy using the contract's `Ns` form. */
export function dmRateLimitMessage(seconds: number): string {
  const value = Math.max(1, Math.ceil(seconds));
  return `You're sending messages too quickly. Try again in ${value}s.`;
}

function dmConnectivityCopy(kind: 'send' | 'action'): DmActionErrorCopy {
  const offline = offlineNow();
  return {
    tone: 'danger',
    icon: offline ? 'wifi-off' : 'triangle-alert',
    message: offline
      ? kind === 'send'
        ? "You're offline. Reconnect to send messages."
        : "You're offline. Reconnect to continue."
      : "Can't reach Vimto right now. Try again in a moment.",
    cooldownSecs: null,
    stale: false,
  };
}

/** Send-message failures: draft is preserved and the alert stays inline. */
export function describeDmSendError(error: unknown): DmSendErrorCopy {
  if (!(error instanceof ApiError)) {
    return {
      tone: 'danger',
      icon: 'triangle-alert',
      message: 'Something went wrong on our side. Try again.',
      cooldownSecs: null,
      conversationGone: false,
    };
  }
  if (error.isConnectivityError) {
    const base = dmConnectivityCopy('send');
    return { ...base, conversationGone: false };
  }
  switch (error.status) {
    case 429: {
      const secs = error.retryAfterSecs !== null && error.retryAfterSecs > 0 ? error.retryAfterSecs : 5;
      return {
        tone: 'warning',
        icon: 'clock',
        message: dmRateLimitMessage(secs),
        cooldownSecs: secs,
        conversationGone: false,
      };
    }
    case 404:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: 'This conversation is no longer available.',
        cooldownSecs: null,
        conversationGone: true,
      };
    case 403:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: 'You can only message friends.',
        cooldownSecs: null,
        conversationGone: false,
      };
    case 400:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: error.message || 'Check your message and try again.',
        cooldownSecs: null,
        conversationGone: false,
      };
    default:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: 'Something went wrong on our side. Try again.',
        cooldownSecs: null,
        conversationGone: false,
      };
  }
}

/** POST /v1/dms start-conversation failures (400 self, 404 user, 403 not friends, 429). */
export function describeDmStartError(error: unknown): DmActionErrorCopy {
  if (!(error instanceof ApiError)) {
    return { tone: 'danger', icon: 'triangle-alert', message: "Couldn't start that conversation. Try again.", cooldownSecs: null, stale: false };
  }
  if (error.isConnectivityError) {
    const offline = offlineNow();
    return {
      tone: 'danger',
      icon: offline ? 'wifi-off' : 'triangle-alert',
      message: offline ? "You're offline. Reconnect to message friends." : "Can't reach Vimto right now. Try again in a moment.",
      cooldownSecs: null,
      stale: false,
    };
  }
  switch (error.status) {
    case 400: {
      const raw = error.message || '';
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: /self|yourself/i.test(raw) ? 'Cannot message yourself.' : raw || "Couldn't start that conversation. Try again.",
        cooldownSecs: null,
        stale: false,
      };
    }
    case 404:
      return { tone: 'danger', icon: 'triangle-alert', message: 'User not found.', cooldownSecs: null, stale: false };
    case 403:
      return { tone: 'danger', icon: 'triangle-alert', message: 'You can only message friends.', cooldownSecs: null, stale: false };
    case 429: {
      const secs = error.retryAfterSecs !== null && error.retryAfterSecs > 0 ? error.retryAfterSecs : 5;
      return { tone: 'warning', icon: 'clock', message: dmRateLimitMessage(secs), cooldownSecs: secs, stale: false };
    }
    default:
      return { tone: 'danger', icon: 'triangle-alert', message: "Couldn't start that conversation. Try again.", cooldownSecs: null, stale: false };
  }
}

export function describeDmListFailure(error: unknown): DmLoadFailureCopy {
  if (error instanceof ApiError) {
    if (error.isConnectivityError) {
      return {
        tone: 'neutral',
        overline: 'Offline',
        title: offlineNow() ? "You're offline" : "Can't reach Vimto right now",
        body: 'Check your connection and try again.',
      };
    }
    if (error.status === 429) {
      const secs = error.retryAfterSecs !== null && error.retryAfterSecs > 0 ? error.retryAfterSecs : 5;
      return {
        tone: 'neutral',
        overline: 'Rate limited',
        title: dmRateLimitMessage(secs),
        body: 'Wait a moment before trying again.',
      };
    }
  }
  return {
    tone: 'error',
    overline: 'Error',
    title: "We couldn't load your messages.",
    body: 'Something went wrong on our side. Try again.',
  };
}

export function describeDmHistoryFailure(error: unknown): DmLoadFailureCopy {
  if (error instanceof ApiError) {
    if (error.isConnectivityError) {
      return {
        tone: 'neutral',
        overline: 'Offline',
        title: offlineNow() ? "You're offline" : "Can't reach Vimto right now",
        body: 'Check your connection and try again.',
      };
    }
    if (error.status === 404) {
      return {
        tone: 'error',
        overline: 'Unavailable',
        title: 'This conversation is no longer available.',
        body: 'It may have been removed, or you no longer have access.',
      };
    }
    if (error.status === 403) {
      return {
        tone: 'error',
        overline: 'No access',
        title: 'You can only message friends.',
        body: 'History stays read-only after a friendship ends.',
      };
    }
  }
  return {
    tone: 'error',
    overline: 'Error',
    title: "We couldn't load messages.",
    body: 'Something went wrong on our side. Try again.',
  };
}

/** Edit failures; 409/404 mean the message vanished and should become a tombstone + refetch. */
export function describeDmEditError(error: unknown): DmActionErrorCopy {
  if (!(error instanceof ApiError)) {
    return { tone: 'danger', icon: 'triangle-alert', message: "Couldn't save the message. Try again.", cooldownSecs: null, stale: false };
  }
  if (error.isConnectivityError) return dmConnectivityCopy('action');
  switch (error.status) {
    case 409:
      return { tone: 'warning', icon: 'triangle-alert', message: 'This message has been deleted.', cooldownSecs: null, stale: true };
    case 404:
      return { tone: 'danger', icon: 'triangle-alert', message: 'This message is no longer available.', cooldownSecs: null, stale: true };
    case 403:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: error.message || 'Only the author can edit this message.',
        cooldownSecs: null,
        stale: false,
      };
    case 429: {
      const secs = error.retryAfterSecs !== null && error.retryAfterSecs > 0 ? error.retryAfterSecs : null;
      return { tone: 'warning', icon: 'clock', message: dmRateLimitMessage(secs ?? 5), cooldownSecs: secs, stale: false };
    }
    case 400:
      return { tone: 'danger', icon: 'triangle-alert', message: error.message || 'Check the message and try again.', cooldownSecs: null, stale: false };
    default:
      return { tone: 'danger', icon: 'triangle-alert', message: "Couldn't save the message. Try again.", cooldownSecs: null, stale: false };
  }
}

/** Delete failures; 404/409 mean the message is already gone/stale. */
export function describeDmDeleteError(error: unknown): DmActionErrorCopy {
  if (!(error instanceof ApiError)) {
    return { tone: 'danger', icon: 'triangle-alert', message: "Couldn't delete the message. Try again.", cooldownSecs: null, stale: false };
  }
  if (error.isConnectivityError) return dmConnectivityCopy('action');
  switch (error.status) {
    case 409:
      return { tone: 'warning', icon: 'triangle-alert', message: 'This message has been deleted.', cooldownSecs: null, stale: true };
    case 404:
      return { tone: 'danger', icon: 'triangle-alert', message: 'This message is no longer available.', cooldownSecs: null, stale: true };
    case 403:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: error.message || 'You can only delete your own messages.',
        cooldownSecs: null,
        stale: false,
      };
    case 429: {
      const secs = error.retryAfterSecs !== null && error.retryAfterSecs > 0 ? error.retryAfterSecs : null;
      return { tone: 'warning', icon: 'clock', message: dmRateLimitMessage(secs ?? 5), cooldownSecs: secs, stale: false };
    }
    default:
      return { tone: 'danger', icon: 'triangle-alert', message: "Couldn't delete the message. Try again.", cooldownSecs: null, stale: false };
  }
}
