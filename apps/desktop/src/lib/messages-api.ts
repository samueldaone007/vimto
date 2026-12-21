// Typed Phase 4 messaging API: history, send, edit, tombstone delete, and
// channel read markers. All calls go through `authedRequest` (Bearer + the
// existing single-flight 401 refresh) and responses are validated with runtime
// guards rather than blind casts.

import { API_BASE_URL, ApiError } from './api';
import { parsePublicUser, type PublicUser } from './auth-api';
import { authedRequest } from '../features/auth/session';

export const MESSAGE_MAX_CHARS = 4000;
export const MESSAGE_PAGE_LIMIT = 50;

export interface Message {
  id: string;
  channel_id: string;
  author_id: string;
  author: PublicUser;
  /** `null` for tombstoned messages. */
  content: string | null;
  created_at: string;
  edited_at: string | null;
  deleted_at: string | null;
}

export interface ChannelRead {
  channel_id: string;
  last_read_message_id: string;
  updated_at: string;
}

export interface MessagePage {
  /** Newest first, as returned by the server. */
  messages: Message[];
  next_before: string | null;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function nullableString(value: unknown): string | null | undefined {
  if (value === null || value === undefined) return null;
  return typeof value === 'string' ? value : undefined;
}

export function parseMessage(value: unknown): Message | null {
  if (!isRecord(value)) return null;
  const { id, channel_id, author_id, author, content, created_at, edited_at, deleted_at } = value;
  if (typeof id !== 'string' || typeof channel_id !== 'string' || typeof author_id !== 'string') return null;
  if (typeof created_at !== 'string') return null;
  const parsedAuthor = parsePublicUser(author);
  if (!parsedAuthor) return null;
  const parsedEdited = nullableString(edited_at);
  const parsedDeleted = nullableString(deleted_at);
  if (parsedEdited === undefined || parsedDeleted === undefined) return null;
  if (content !== null && typeof content !== 'string') return null;
  return {
    id,
    channel_id,
    author_id,
    author: parsedAuthor,
    content: typeof content === 'string' ? content : null,
    created_at,
    edited_at: parsedEdited,
    deleted_at: parsedDeleted,
  };
}

export function parseChannelRead(value: unknown): ChannelRead | null {
  if (!isRecord(value)) return null;
  const { channel_id, last_read_message_id, updated_at } = value;
  if (typeof channel_id !== 'string' || typeof last_read_message_id !== 'string' || typeof updated_at !== 'string') {
    return null;
  }
  return { channel_id, last_read_message_id, updated_at };
}

function parseMessageEnvelope(payload: unknown, url: string): Message {
  if (isRecord(payload)) {
    const message = parseMessage(payload.message);
    if (message) return message;
  }
  throw new ApiError('Backend returned an unexpected message payload', { kind: 'parse', url });
}

function parseMessagePage(payload: unknown, url: string): MessagePage {
  if (isRecord(payload) && Array.isArray(payload.messages)) {
    const messages: Message[] = [];
    for (const raw of payload.messages as unknown[]) {
      const parsed = parseMessage(raw);
      if (!parsed) throw new ApiError('Backend returned an unexpected message payload', { kind: 'parse', url });
      messages.push(parsed);
    }
    const rawNext = payload.next_before;
    if (rawNext !== null && rawNext !== undefined && typeof rawNext !== 'string') {
      throw new ApiError('Backend returned an unexpected message payload', { kind: 'parse', url });
    }
    return { messages, next_before: typeof rawNext === 'string' ? rawNext : null };
  }
  throw new ApiError('Backend returned an unexpected message list payload', { kind: 'parse', url });
}

function parseReadEnvelope(payload: unknown, url: string): ChannelRead {
  if (isRecord(payload)) {
    const read = parseChannelRead(payload.read);
    if (read) return read;
  }
  throw new ApiError('Backend returned an unexpected read-state payload', { kind: 'parse', url });
}

function messagesUrl(channelId: string): string {
  return `${API_BASE_URL}/v1/channels/${encodeURIComponent(channelId)}/messages`;
}

export interface ListMessagesOptions {
  before?: string | null;
  limit?: number;
}

/** GET /v1/channels/{id}/messages?before=&limit= → newest first. */
export async function listMessages(
  channelId: string,
  options: ListMessagesOptions = {},
  signal?: AbortSignal,
): Promise<MessagePage> {
  const params = new URLSearchParams();
  if (options.before) params.set('before', options.before);
  if (options.limit !== undefined) params.set('limit', String(options.limit));
  const query = params.toString();
  const path = `/v1/channels/${encodeURIComponent(channelId)}/messages${query ? `?${query}` : ''}`;
  const payload = await authedRequest<unknown>(path, { signal });
  return parseMessagePage(payload, messagesUrl(channelId));
}

/** POST /v1/channels/{id}/messages { content } → 201 { message }. */
export async function sendMessage(channelId: string, content: string): Promise<Message> {
  const path = `/v1/channels/${encodeURIComponent(channelId)}/messages`;
  const payload = await authedRequest<unknown>(path, { method: 'POST', body: { content } });
  return parseMessageEnvelope(payload, messagesUrl(channelId));
}

/** PATCH /v1/messages/{id} { content } → 200 { message }. */
export async function editMessage(messageId: string, content: string): Promise<Message> {
  const path = `/v1/messages/${encodeURIComponent(messageId)}`;
  const payload = await authedRequest<unknown>(path, { method: 'PATCH', body: { content } });
  return parseMessageEnvelope(payload, `${API_BASE_URL}${path}`);
}

/** DELETE /v1/messages/{id} → 200 { message } (tombstoned). */
export async function deleteMessage(messageId: string): Promise<Message> {
  const path = `/v1/messages/${encodeURIComponent(messageId)}`;
  const payload = await authedRequest<unknown>(path, { method: 'DELETE' });
  return parseMessageEnvelope(payload, `${API_BASE_URL}${path}`);
}

/** POST /v1/channels/{id}/read { last_read_message_id } → 200 { read }. */
export async function markChannelRead(channelId: string, lastReadMessageId: string): Promise<ChannelRead> {
  const path = `/v1/channels/${encodeURIComponent(channelId)}/read`;
  const payload = await authedRequest<unknown>(path, {
    method: 'POST',
    body: { last_read_message_id: lastReadMessageId },
  });
  return parseReadEnvelope(payload, `${API_BASE_URL}${path}`);
}

/** Number of Unicode scalar values (matches the server's chars().count()). */
export function charCount(value: string): number {
  return Array.from(value).length;
}

/** Truncate to at most `max` Unicode scalar values. */
export function truncateChars(value: string, max: number): { value: string; truncated: boolean } {
  const chars = Array.from(value);
  if (chars.length <= max) return { value, truncated: false };
  return { value: chars.slice(0, max).join(''), truncated: true };
}
