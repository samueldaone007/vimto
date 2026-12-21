// useMessages — data layer for one text channel's history.
// Loads the newest page (50) on open, paginates older messages with the
// `next_before` cursor, receives live message.created/updated/deleted events
// idempotently (dedupe/upsert by message id), and refreshes the latest page on
// every realtime `ready` (reconnect resync). Uses generation guards so a slow
// response for an old channel or an aborted request can never win.

import { useCallback, useEffect, useRef, useState } from 'react';
import { listMessages, type Message } from '../../lib/messages-api';
import { isAbortError, isSessionExpiredError } from '../auth/error-copy';
import { useRealtime } from '../realtime/RealtimeProvider';

export type MessagesStatus = 'loading' | 'ready' | 'error';

function compareIds(a: string, b: string): number {
  if (a < b) return -1;
  if (a > b) return 1;
  return 0;
}

function sortAscending(list: Message[]): Message[] {
  return [...list].sort((a, b) => compareIds(a.id, b.id));
}

/** Upsert by id, keeping chronological order; tombstones are never resurrected. */
export function mergeMessage(existing: Message[], incoming: Message): Message[] {
  const index = existing.findIndex((message) => message.id === incoming.id);
  if (index >= 0) {
    const current = existing[index];
    if (current && current.deleted_at !== null && incoming.deleted_at === null) return existing;
    const next = existing.slice();
    next[index] = incoming;
    return next;
  }
  let insertAt = existing.length;
  for (let i = 0; i < existing.length; i += 1) {
    const candidate = existing[i];
    if (candidate && compareIds(candidate.id, incoming.id) > 0) {
      insertAt = i;
      break;
    }
  }
  const next = existing.slice();
  next.splice(insertAt, 0, incoming);
  return next;
}

export interface UseMessagesResult {
  messages: Message[];
  status: MessagesStatus;
  error: unknown;
  nextBefore: string | null;
  loadingOlder: boolean;
  olderError: unknown | null;
  retry: () => void;
  loadOlder: () => Promise<void>;
  refreshLatest: () => Promise<void>;
  upsertMessage: (message: Message) => void;
  tombstoneMessage: (messageId: string, deletedAt?: string) => void;
}

export function useMessages(channelId: string): UseMessagesResult {
  const { subscribe, readyGeneration } = useRealtime();

  const [messages, setMessages] = useState<Message[]>([]);
  const messagesRef = useRef<Message[]>([]);
  messagesRef.current = messages;

  const [status, setStatus] = useState<MessagesStatus>('loading');
  const statusRef = useRef<MessagesStatus>('loading');
  statusRef.current = status;
  const [error, setError] = useState<unknown>(null);
  const [nextBefore, setNextBefore] = useState<string | null>(null);
  const nextBeforeRef = useRef<string | null>(null);
  nextBeforeRef.current = nextBefore;
  const [loadingOlder, setLoadingOlder] = useState(false);
  const loadingOlderRef = useRef(false);
  const [olderError, setOlderError] = useState<unknown>(null);

  const reqIdRef = useRef(0);
  const abortRef = useRef<AbortController | null>(null);
  const olderReqIdRef = useRef(0);
  const channelIdRef = useRef(channelId);
  channelIdRef.current = channelId;

  const loadLatest = useCallback(
    async (silent: boolean): Promise<void> => {
      const requestedChannel = channelId;
      const reqId = ++reqIdRef.current;
      abortRef.current?.abort();
      const controller = new AbortController();
      abortRef.current = controller;
      if (!silent) {
        setStatus('loading');
        setError(null);
      }
      try {
        const page = await listMessages(requestedChannel, { limit: 50 }, controller.signal);
        if (reqId !== reqIdRef.current || channelIdRef.current !== requestedChannel) return;
        setMessages(sortAscending(page.messages));
        setNextBefore(page.next_before);
        setStatus('ready');
        setError(null);
        setOlderError(null);
        setLoadingOlder(false);
        loadingOlderRef.current = false;
        olderReqIdRef.current += 1;
      } catch (err) {
        if (reqId !== reqIdRef.current) return;
        if (isAbortError(err) || isSessionExpiredError(err)) return;
        if (silent && statusRef.current === 'ready') return;
        setError(err);
        setStatus('error');
      }
    },
    [channelId],
  );

  const retry = useCallback((): void => {
    void loadLatest(false);
  }, [loadLatest]);

  const refreshLatest = useCallback(async (): Promise<void> => {
    await loadLatest(true);
  }, [loadLatest]);

  const loadOlder = useCallback(async (): Promise<void> => {
    if (loadingOlderRef.current || statusRef.current !== 'ready') return;
    const cursor = nextBeforeRef.current;
    if (!cursor) return;
    const requestedChannel = channelIdRef.current;
    const olderReqId = ++olderReqIdRef.current;
    loadingOlderRef.current = true;
    setLoadingOlder(true);
    setOlderError(null);
    try {
      const page = await listMessages(requestedChannel, { before: cursor, limit: 50 });
      if (olderReqId !== olderReqIdRef.current || channelIdRef.current !== requestedChannel) return;
      const older = sortAscending(page.messages);
      setMessages((current) => {
        const seen = new Set(current.map((message) => message.id));
        const merged = current.slice();
        for (const message of older) {
          if (!seen.has(message.id)) {
            seen.add(message.id);
            merged.push(message);
          }
        }
        return sortAscending(merged);
      });
      setNextBefore(page.next_before);
      nextBeforeRef.current = page.next_before;
    } catch (err) {
      if (olderReqId !== olderReqIdRef.current) return;
      if (isAbortError(err) || isSessionExpiredError(err)) return;
      setOlderError(err);
    } finally {
      if (olderReqId === olderReqIdRef.current) {
        loadingOlderRef.current = false;
        setLoadingOlder(false);
      }
    }
  }, []);

  const upsertMessage = useCallback((incoming: Message): void => {
    setMessages((current) => mergeMessage(current, incoming));
  }, []);

  const tombstoneMessage = useCallback((messageId: string, deletedAt?: string): void => {
    const deletedTime = deletedAt ?? new Date().toISOString();
    setMessages((current) =>
      current.map((message) =>
        message.id === messageId && message.deleted_at === null
          ? { ...message, content: null, deleted_at: deletedTime }
          : message,
      ),
    );
  }, []);

  // Initial load / channel change.
  useEffect(() => {
    setMessages([]);
    messagesRef.current = [];
    setNextBefore(null);
    nextBeforeRef.current = null;
    setStatus('loading');
    setError(null);
    setOlderError(null);
    setLoadingOlder(false);
    loadingOlderRef.current = false;
    olderReqIdRef.current += 1;
    void loadLatest(false);
    return () => {
      abortRef.current?.abort();
      olderReqIdRef.current += 1;
      loadingOlderRef.current = false;
    };
  }, [channelId, loadLatest]);

  // Live message events for this channel.
  useEffect(() => {
    const unsubscribe = subscribe((event) => {
      if (event.type === 'message.created') {
        if (event.message.channel_id === channelId) upsertMessage(event.message);
      } else if (event.type === 'message.updated') {
        if (event.message.channel_id !== channelId) return;
        const known = messagesRef.current.some((message) => message.id === event.message.id);
        if (known) upsertMessage(event.message);
        else void loadLatest(true);
      } else if (event.type === 'message.deleted') {
        if (event.channelId === channelId) tombstoneMessage(event.id, event.deletedAt);
      }
    });
    return unsubscribe;
  }, [subscribe, channelId, upsertMessage, tombstoneMessage, loadLatest]);

  // Reconnect resync: refresh the latest page whenever a new `ready` arrives.
  const lastReadyGenRef = useRef(readyGeneration);
  useEffect(() => {
    if (readyGeneration === lastReadyGenRef.current) return;
    lastReadyGenRef.current = readyGeneration;
    void loadLatest(true);
  }, [readyGeneration, loadLatest]);

  return {
    messages,
    status,
    error,
    nextBefore,
    loadingOlder,
    olderError,
    retry,
    loadOlder,
    refreshLatest,
    upsertMessage,
    tombstoneMessage,
  };
}
