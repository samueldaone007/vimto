// useDms — workspace-level state for 1:1 direct messages (friends-only).
//
// REST is the source of truth: the conversation list loads after auth and on
// every realtime `ready` (reconnect resync); the selected conversation's newest
// page (50) loads on open and on reconnect, and older pages paginate with
// `next_before`. Live WS events upsert idempotently by message id, update the
// conversation preview, track unread counts and drive read markers. State is
// in memory only (no web storage).

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { ToastTone } from '../../components/Toast';
import {
  deleteDirectMessage,
  describeDmDeleteError,
  describeDmSendError,
  dmRateLimitMessage,
  DM_PAGE_LIMIT,
  editDirectMessage,
  listDirectConversations,
  listDirectMessages,
  markDirectRead,
  sendDirectMessage,
  startDirectConversation,
  type DirectConversation,
  type DirectMessage,
  type DmSendErrorCopy,
} from '../../lib/dms-api';
import { playSound } from '../../lib/sounds';
import { isAbortError, isSessionExpiredError } from '../auth/error-copy';
import { useRealtime } from '../realtime/RealtimeProvider';

export type DmListStatus = 'loading' | 'ready' | 'error';
export type DmHistoryStatus = 'loading' | 'ready' | 'error';

export interface UseDmsOptions {
  userId: string;
  /** True while the DM view is the visible workspace view. */
  active: boolean;
  pushToast: (tone: ToastTone, message: string) => void;
}

const READ_DEBOUNCE_MS = 160;
const TYPING_THROTTLE_MS = 3000;
const TYPING_VISIBLE_MS = 4000;

function compareDmIds(a: string, b: string): number {
  if (a < b) return -1;
  if (a > b) return 1;
  return 0;
}

function sortDirectMessages(list: DirectMessage[]): DirectMessage[] {
  return [...list].sort((a, b) => compareDmIds(a.id, b.id));
}

/** Upsert by id in chronological order; tombstones are never resurrected. */
export function mergeDirectMessage(existing: DirectMessage[], incoming: DirectMessage): DirectMessage[] {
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
    if (candidate && compareDmIds(candidate.id, incoming.id) > 0) {
      insertAt = i;
      break;
    }
  }
  const next = existing.slice();
  next.splice(insertAt, 0, incoming);
  return next;
}

function conversationActivity(conversation: DirectConversation): number {
  const raw = conversation.last_message_at ?? conversation.created_at;
  const parsed = Date.parse(raw);
  return Number.isFinite(parsed) ? parsed : 0;
}

function sortConversations(list: DirectConversation[]): DirectConversation[] {
  return [...list].sort((a, b) => {
    const delta = conversationActivity(b) - conversationActivity(a);
    if (delta !== 0) return delta;
    return compareDmIds(b.id, a.id);
  });
}

/** Visible + focused tab check (read markers never advance while hidden/blurred). */
function canReadNow(): boolean {
  if (typeof document === 'undefined') return false;
  if (document.visibilityState !== 'visible') return false;
  if (typeof document.hasFocus === 'function' && !document.hasFocus()) return false;
  return true;
}

export function useDms({ userId, active, pushToast }: UseDmsOptions) {
  const {
    subscribe,
    readyGeneration,
    sendDmTyping,
    status: realtimeStatus,
  } = useRealtime();

  const mountedRef = useRef(true);
  const activeRef = useRef(active);
  activeRef.current = active;
  const userIdRef = useRef(userId);
  userIdRef.current = userId;
  const pushToastRef = useRef(pushToast);
  pushToastRef.current = pushToast;
  const realtimeStatusRef = useRef(realtimeStatus);
  realtimeStatusRef.current = realtimeStatus;

  // ---- conversation list ----
  const [conversations, setConversations] = useState<DirectConversation[]>([]);
  const conversationsRef = useRef(conversations);
  conversationsRef.current = conversations;
  const [listStatus, setListStatus] = useState<DmListStatus>('loading');
  const listStatusRef = useRef<DmListStatus>(listStatus);
  listStatusRef.current = listStatus;
  const [listError, setListError] = useState<unknown>(null);
  const listReqIdRef = useRef(0);
  const listAbortRef = useRef<AbortController | null>(null);

  // ---- selection + history ----
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const selectedIdRef = useRef<string | null>(selectedId);
  selectedIdRef.current = selectedId;

  const [messages, setMessages] = useState<DirectMessage[]>([]);
  const messagesRef = useRef(messages);
  messagesRef.current = messages;
  const [messagesStatus, setMessagesStatus] = useState<DmHistoryStatus>('loading');
  const messagesStatusRef = useRef<DmHistoryStatus>(messagesStatus);
  messagesStatusRef.current = messagesStatus;
  const [messagesError, setMessagesError] = useState<unknown>(null);
  const [nextBefore, setNextBefore] = useState<string | null>(null);
  const nextBeforeRef = useRef<string | null>(nextBefore);
  nextBeforeRef.current = nextBefore;
  const [loadingOlder, setLoadingOlder] = useState(false);
  const loadingOlderRef = useRef(false);
  const [olderError, setOlderError] = useState<unknown>(null);
  const historyReqIdRef = useRef(0);
  const historyAbortRef = useRef<AbortController | null>(null);
  const olderReqIdRef = useRef(0);

  // ---- send state ----
  const [sending, setSending] = useState(false);
  const sendingRef = useRef(false);
  const [sendError, setSendError] = useState<DmSendErrorCopy | null>(null);
  const [cooldownUntil, setCooldownUntil] = useState<number | null>(null);
  const cooldownUntilRef = useRef<number | null>(null);
  const [clockNow, setClockNow] = useState<number>(() => Date.now());
  const lastDmTypingSentRef = useRef(0);

  // ---- typing ----
  const [typing, setTyping] = useState<{ conversationId: string; userId: string } | null>(null);
  const typingTimerRef = useRef<number | null>(null);

  // ---- dedupe / read bookkeeping ----
  const seenCreatedRef = useRef<Map<string, number>>(new Map());
  const readTimersRef = useRef<Map<string, number>>(new Map());
  const pendingReadIdsRef = useRef<Map<string, string>>(new Map());
  const lastReadSentRef = useRef<Map<string, string>>(new Map());

  const loadConversations = useCallback(async (silent: boolean): Promise<DirectConversation[] | null> => {
    const reqId = ++listReqIdRef.current;
    listAbortRef.current?.abort();
    const controller = new AbortController();
    listAbortRef.current = controller;
    if (!silent) {
      setListStatus('loading');
      setListError(null);
    }
    try {
      const list = await listDirectConversations(controller.signal);
      if (reqId !== listReqIdRef.current || !mountedRef.current) return null;
      conversationsRef.current = list;
      setConversations(list);
      setListStatus('ready');
      setListError(null);
      return list;
    } catch (err) {
      if (reqId !== listReqIdRef.current || isAbortError(err) || isSessionExpiredError(err)) return null;
      if (silent && listStatusRef.current === 'ready') return null;
      setListError(err);
      setListStatus('error');
      return null;
    }
  }, []);

  const loadConversationsRef = useRef(loadConversations);
  loadConversationsRef.current = loadConversations;

  const clearTyping = useCallback((): void => {
    if (typingTimerRef.current !== null) {
      window.clearTimeout(typingTimerRef.current);
      typingTimerRef.current = null;
    }
    setTyping(null);
  }, []);

  const markSeenCreated = useCallback((messageId: string): void => {
    const seen = seenCreatedRef.current;
    seen.set(messageId, Date.now());
    const cutoff = Date.now() - 10 * 60_000;
    for (const [id, at] of seen) {
      if (at < cutoff) seen.delete(id);
      else break;
    }
    while (seen.size > 600) {
      const oldest = seen.keys().next().value as string | undefined;
      if (oldest === undefined) break;
      seen.delete(oldest);
    }
  }, []);

  /** Debounced forward-only read marker; optimistically clears unread while viewing. */
  const scheduleRead = useCallback((conversationId: string, messageId: string, delay = READ_DEBOUNCE_MS): void => {
    pendingReadIdsRef.current.set(conversationId, messageId);
    setConversations((current) => {
      if (!current.some((item) => item.id === conversationId && item.unread_count > 0)) return current;
      const next = current.map((item) =>
        item.id === conversationId && item.unread_count > 0 ? { ...item, unread_count: 0 } : item,
      );
      conversationsRef.current = next;
      return next;
    });
    const existing = readTimersRef.current.get(conversationId);
    if (existing !== undefined) window.clearTimeout(existing);
    const timer = window.setTimeout(() => {
      readTimersRef.current.delete(conversationId);
      const pendingId = pendingReadIdsRef.current.get(conversationId);
      if (!pendingId) return;
      pendingReadIdsRef.current.delete(conversationId);
      if (lastReadSentRef.current.get(conversationId) === pendingId) return;
      lastReadSentRef.current.set(conversationId, pendingId);
      void markDirectRead(conversationId, pendingId)
        .then((read) => {
          if (!mountedRef.current) return;
          setConversations((current) => {
            let changed = false;
            const next = current.map((item) => {
              if (item.id !== conversationId) return item;
              const lastId = item.last_message?.id ?? null;
              const coversLatest =
                lastId === null ||
                compareDmIds(lastId, read.last_read_message_id) <= 0 ||
                lastId === item.last_read_message_id;
              const nextRead =
                item.last_read_message_id !== null &&
                compareDmIds(item.last_read_message_id, read.last_read_message_id) > 0
                  ? item.last_read_message_id
                  : read.last_read_message_id;
              const nextUnread = coversLatest ? 0 : item.unread_count;
              if (nextRead === item.last_read_message_id && nextUnread === item.unread_count) return item;
              changed = true;
              return { ...item, last_read_message_id: nextRead, unread_count: nextUnread };
            });
            if (!changed) return current;
            conversationsRef.current = next;
            return next;
          });
        })
        .catch(() => {
          if (lastReadSentRef.current.get(conversationId) === pendingId) {
            lastReadSentRef.current.delete(conversationId);
          }
        });
    }, delay);
    readTimersRef.current.set(conversationId, timer);
  }, []);

  const selectConversation = useCallback(
    (conversationId: string | null): void => {
      if (conversationId === selectedIdRef.current) return;
      selectedIdRef.current = conversationId;
      setSelectedId(conversationId);
      clearTyping();
      lastDmTypingSentRef.current = 0;
      setSendError((current) =>
        current && current.cooldownSecs !== null && cooldownUntilRef.current !== null && Date.now() < cooldownUntilRef.current
          ? current
          : null,
      );
      if (conversationId && canReadNow()) {
        setConversations((current) => {
          if (!current.some((item) => item.id === conversationId && item.unread_count > 0)) return current;
          const next = current.map((item) =>
            item.id === conversationId && item.unread_count > 0 ? { ...item, unread_count: 0 } : item,
          );
          conversationsRef.current = next;
          return next;
        });
      }
    },
    [clearTyping],
  );

  const loadLatestMessages = useCallback(async (conversationId: string, silent: boolean): Promise<void> => {
    const reqId = ++historyReqIdRef.current;
    historyAbortRef.current?.abort();
    const controller = new AbortController();
    historyAbortRef.current = controller;
    if (!silent) {
      messagesStatusRef.current = 'loading';
      setMessagesStatus('loading');
      setMessagesError(null);
    }
    try {
      let page = await listDirectMessages(conversationId, { limit: DM_PAGE_LIMIT }, controller.signal);
      if (reqId !== historyReqIdRef.current || selectedIdRef.current !== conversationId || !mountedRef.current) return;

      // Reconnect catch-up: when the latest page is full and none of it was
      // already known, walk `next_before` a few pages to close the gap.
      const knownIds = new Set(messagesRef.current.map((message) => message.id));
      let collected = [...page.messages];
      const initialNextBefore = page.next_before;
      if (silent && knownIds.size > 0) {
        let cursor = page.next_before;
        let guard = 0;
        while (
          cursor &&
          page.messages.length === DM_PAGE_LIMIT &&
          !page.messages.some((message) => knownIds.has(message.id)) &&
          guard < 5
        ) {
          const older = await listDirectMessages(conversationId, { before: cursor, limit: DM_PAGE_LIMIT }, controller.signal);
          if (reqId !== historyReqIdRef.current || selectedIdRef.current !== conversationId || !mountedRef.current) return;
          collected = [...collected, ...older.messages];
          cursor = older.next_before;
          page = older;
          guard += 1;
        }
      }

      if (silent && messagesRef.current.length > 0) {
        // Merge newest pages into the loaded history idempotently (no dupes,
        // no reordering, tombstones never resurrected, loaded older pages stay).
        setMessages((current) => {
          let merged = current;
          for (const message of collected) merged = mergeDirectMessage(merged, message);
          merged = sortDirectMessages(merged);
          messagesRef.current = merged;
          return merged;
        });
      } else {
        const sorted = sortDirectMessages(collected);
        messagesRef.current = sorted;
        setMessages(sorted);
        nextBeforeRef.current = initialNextBefore;
        setNextBefore(initialNextBefore);
        setOlderError(null);
        setLoadingOlder(false);
        loadingOlderRef.current = false;
        olderReqIdRef.current += 1;
      }
      messagesStatusRef.current = 'ready';
      setMessagesStatus('ready');
      setMessagesError(null);
    } catch (err) {
      if (reqId !== historyReqIdRef.current) return;
      if (isAbortError(err) || isSessionExpiredError(err)) return;
      if (silent && messagesStatusRef.current === 'ready') return;
      messagesStatusRef.current = 'error';
      setMessagesError(err);
      setMessagesStatus('error');
    }
  }, []);

  const loadLatestMessagesRef = useRef(loadLatestMessages);
  loadLatestMessagesRef.current = loadLatestMessages;

  const loadOlder = useCallback(async (): Promise<void> => {
    if (loadingOlderRef.current || messagesStatusRef.current !== 'ready') return;
    const conversationId = selectedIdRef.current;
    const cursor = nextBeforeRef.current;
    if (!conversationId || !cursor) return;
    const olderReqId = ++olderReqIdRef.current;
    loadingOlderRef.current = true;
    setLoadingOlder(true);
    setOlderError(null);
    try {
      const page = await listDirectMessages(conversationId, { before: cursor, limit: DM_PAGE_LIMIT });
      if (olderReqId !== olderReqIdRef.current || selectedIdRef.current !== conversationId || !mountedRef.current) return;
      setMessages((current) => {
        let merged = current;
        for (const message of page.messages) merged = mergeDirectMessage(merged, message);
        merged = sortDirectMessages(merged);
        messagesRef.current = merged;
        return merged;
      });
      nextBeforeRef.current = page.next_before;
      setNextBefore(page.next_before);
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

  const retryList = useCallback((): void => {
    void loadConversations(false);
  }, [loadConversations]);

  const retryMessages = useCallback((): void => {
    const conversationId = selectedIdRef.current;
    if (conversationId) void loadLatestMessages(conversationId, false);
  }, [loadLatestMessages]);

  const applyMessageToHistory = useCallback((message: DirectMessage): void => {
    if (selectedIdRef.current !== message.conversation_id) return;
    setMessages((current) => {
      const next = mergeDirectMessage(current, message);
      messagesRef.current = next;
      return next;
    });
  }, []);

  const tombstoneHistoryMessage = useCallback((messageId: string, deletedAt: string): void => {
    setMessages((current) => {
      let changed = false;
      const next = current.map((message) => {
        if (message.id === messageId && message.deleted_at === null) {
          changed = true;
          return { ...message, content: null, deleted_at: deletedAt };
        }
        return message;
      });
      if (!changed) return current;
      messagesRef.current = next;
      return next;
    });
  }, []);

  const applyCreatedToConversations = useCallback((message: DirectMessage, viewingNow: boolean): void => {
    setConversations((current) => {
      const index = current.findIndex((item) => item.id === message.conversation_id);
      if (index < 0) return current;
      const conversation = current[index];
      if (!conversation) return current;
      const existingLast = conversation.last_message;
      const prevTime = existingLast ? Date.parse(existingLast.created_at) : Number.NEGATIVE_INFINITY;
      const nextTime = Date.parse(message.created_at);
      const isNewLast =
        !existingLast ||
        !Number.isFinite(prevTime) ||
        !Number.isFinite(nextTime) ||
        nextTime >= prevTime ||
        existingLast.id === message.id;
      const peerMessage = message.author_id !== userIdRef.current;
      let unread = conversation.unread_count;
      if (peerMessage) unread = viewingNow ? 0 : conversation.unread_count + 1;
      const updated: DirectConversation = {
        ...conversation,
        last_message: isNewLast ? message : existingLast,
        last_message_at: isNewLast ? message.created_at : conversation.last_message_at,
        unread_count: unread,
      };
      const next = current.slice();
      next[index] = updated;
      const sorted = sortConversations(next);
      conversationsRef.current = sorted;
      return sorted;
    });
  }, []);

  const applyUpdatedToConversations = useCallback((message: DirectMessage): void => {
    setConversations((current) => {
      let changed = false;
      const next = current.map((item) => {
        if (item.id !== message.conversation_id) return item;
        if (!item.last_message || item.last_message.id !== message.id) return item;
        changed = true;
        return { ...item, last_message: message };
      });
      if (!changed) return current;
      conversationsRef.current = next;
      return next;
    });
  }, []);

  const applyDeletedToConversations = useCallback((conversationId: string, messageId: string, deletedAt: string): void => {
    setConversations((current) => {
      let changed = false;
      const next = current.map((item) => {
        if (item.id !== conversationId) return item;
        if (!item.last_message || item.last_message.id !== messageId) return item;
        if (item.last_message.deleted_at !== null) return item;
        changed = true;
        return {
          ...item,
          last_message: { ...item.last_message, content: null, deleted_at: deletedAt },
        };
      });
      if (!changed) return current;
      conversationsRef.current = next;
      return next;
    });
  }, []);

  /** 409/404 during edit: tombstone locally, refetch latest, and toast. */
  const markMessageGone = useCallback(
    (messageId: string, notice?: string): void => {
      const conversationId = selectedIdRef.current;
      const deletedAt = new Date().toISOString();
      tombstoneHistoryMessage(messageId, deletedAt);
      if (conversationId) {
        applyDeletedToConversations(conversationId, messageId, deletedAt);
        void loadLatestMessagesRef.current(conversationId, true);
      }
      if (notice) pushToastRef.current('error', notice);
    },
    [applyDeletedToConversations, tombstoneHistoryMessage],
  );

  const startConversation = useCallback(
    async (friendUserId: string): Promise<DirectConversation> => {
      const conversation = await startDirectConversation(friendUserId);
      if (!mountedRef.current) return conversation;
      setConversations((current) => {
        const next = sortConversations([conversation, ...current.filter((item) => item.id !== conversation.id)]);
        conversationsRef.current = next;
        return next;
      });
      selectConversation(conversation.id);
      return conversation;
    },
    [selectConversation],
  );

  const notifyTyping = useCallback((): void => {
    const conversationId = selectedIdRef.current;
    if (!conversationId) return;
    if (realtimeStatusRef.current !== 'connected') return;
    const now = Date.now();
    if (now - lastDmTypingSentRef.current < TYPING_THROTTLE_MS) return;
    lastDmTypingSentRef.current = now;
    sendDmTyping(conversationId);
  }, [sendDmTyping]);

  const sendMessage = useCallback(
    async (content: string): Promise<boolean> => {
      if (sendingRef.current) return false;
      const conversationId = selectedIdRef.current;
      if (!conversationId) return false;
      if (content.trim().length === 0) return false;
      if (cooldownUntilRef.current !== null && Date.now() < cooldownUntilRef.current) return false;
      sendingRef.current = true;
      setSending(true);
      setSendError(null);
      try {
        const created = await sendDirectMessage(conversationId, content);
        if (!mountedRef.current) return true;
        markSeenCreated(created.id);
        if (selectedIdRef.current === conversationId) applyMessageToHistory(created);
        setConversations((current) => {
          const index = current.findIndex((item) => item.id === conversationId);
          if (index < 0) return current;
          const conversation = current[index];
          if (!conversation) return current;
          const prevTime = conversation.last_message ? Date.parse(conversation.last_message.created_at) : Number.NEGATIVE_INFINITY;
          const nextTime = Date.parse(created.created_at);
          const isNewLast =
            !conversation.last_message ||
            !Number.isFinite(prevTime) ||
            !Number.isFinite(nextTime) ||
            nextTime >= prevTime ||
            conversation.last_message.id === created.id;
          const updated: DirectConversation = {
            ...conversation,
            last_message: isNewLast ? created : conversation.last_message,
            last_message_at: isNewLast ? created.created_at : conversation.last_message_at,
          };
          const next = current.slice();
          next[index] = updated;
          const sorted = sortConversations(next);
          conversationsRef.current = sorted;
          return sorted;
        });
        lastDmTypingSentRef.current = 0;
        return true;
      } catch (err) {
        if (isSessionExpiredError(err)) return false;
        if (!mountedRef.current) return false;
        const copy = describeDmSendError(err);
        if (copy.cooldownSecs !== null && copy.cooldownSecs > 0) {
          const until = Date.now() + copy.cooldownSecs * 1000;
          cooldownUntilRef.current = until;
          setClockNow(Date.now());
          setCooldownUntil(until);
        }
        if (copy.conversationGone) void loadConversationsRef.current(true);
        if (selectedIdRef.current === conversationId) {
          setSendError(copy);
        } else {
          // The user switched conversations while the request was in flight.
          pushToastRef.current('error', copy.message);
        }
        return false;
      } finally {
        sendingRef.current = false;
        if (mountedRef.current) setSending(false);
      }
    },
    [applyMessageToHistory, markSeenCreated],
  );

  const editMessage = useCallback(async (messageId: string, content: string): Promise<void> => {
    const updated = await editDirectMessage(messageId, content);
    if (!mountedRef.current) return;
    applyMessageToHistory(updated);
    applyUpdatedToConversations(updated);
  }, [applyMessageToHistory, applyUpdatedToConversations]);

  const deleteMessage = useCallback(
    async (messageId: string): Promise<{ ok: boolean; message?: string }> => {
      try {
        const updated = await deleteDirectMessage(messageId);
        if (mountedRef.current) {
          applyMessageToHistory(updated);
          applyUpdatedToConversations(updated);
        }
        return { ok: true };
      } catch (err) {
        if (isSessionExpiredError(err)) return { ok: true };
        const copy = describeDmDeleteError(err);
        if (copy.stale) {
          markMessageGone(messageId, copy.message);
          return { ok: true };
        }
        return { ok: false, message: copy.message };
      }
    },
    [applyMessageToHistory, applyUpdatedToConversations, markMessageGone],
  );

  // ---- initial load / user switch ----
  const lastReadyGenRef = useRef(readyGeneration);
  useEffect(() => {
    mountedRef.current = true;
    lastReadyGenRef.current = readyGeneration;
    listReqIdRef.current += 1;
    listAbortRef.current?.abort();
    historyReqIdRef.current += 1;
    historyAbortRef.current?.abort();
    olderReqIdRef.current += 1;
    for (const timer of readTimersRef.current.values()) window.clearTimeout(timer);
    readTimersRef.current.clear();
    pendingReadIdsRef.current.clear();
    lastReadSentRef.current.clear();
    seenCreatedRef.current.clear();
    if (typingTimerRef.current !== null) {
      window.clearTimeout(typingTimerRef.current);
      typingTimerRef.current = null;
    }
    cooldownUntilRef.current = null;
    sendingRef.current = false;
    loadingOlderRef.current = false;
    messagesRef.current = [];
    nextBeforeRef.current = null;
    messagesStatusRef.current = 'loading';
    listStatusRef.current = 'loading';
    conversationsRef.current = [];
    selectedIdRef.current = null;

    setConversations([]);
    setSelectedId(null);
    setMessages([]);
    setNextBefore(null);
    setLoadingOlder(false);
    setOlderError(null);
    setMessagesError(null);
    setMessagesStatus('loading');
    setSending(false);
    setSendError(null);
    setCooldownUntil(null);
    setTyping(null);
    setListError(null);
    setListStatus('loading');
    void loadConversationsRef.current(false);

    return () => {
      mountedRef.current = false;
      listAbortRef.current?.abort();
      historyAbortRef.current?.abort();
      for (const timer of readTimersRef.current.values()) window.clearTimeout(timer);
      readTimersRef.current.clear();
      if (typingTimerRef.current !== null) {
        window.clearTimeout(typingTimerRef.current);
        typingTimerRef.current = null;
      }
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [userId]);

  // ---- history load on conversation change / clear on deselect ----
  useEffect(() => {
    historyReqIdRef.current += 1;
    historyAbortRef.current?.abort();
    olderReqIdRef.current += 1;
    loadingOlderRef.current = false;
    messagesRef.current = [];
    nextBeforeRef.current = null;
    setMessages([]);
    setNextBefore(null);
    setLoadingOlder(false);
    setOlderError(null);
    setMessagesError(null);
    if (!selectedId) {
      messagesStatusRef.current = 'ready';
      setMessagesStatus('ready');
      return;
    }
    messagesStatusRef.current = 'loading';
    setMessagesStatus('loading');
    void loadLatestMessages(selectedId, false);
    return () => {
      historyAbortRef.current?.abort();
      olderReqIdRef.current += 1;
    };
  }, [selectedId, loadLatestMessages]);

  // ---- reconnect / ready resync ----
  useEffect(() => {
    if (readyGeneration === lastReadyGenRef.current) return;
    lastReadyGenRef.current = readyGeneration;
    clearTyping();
    void loadConversationsRef.current(true);
    const conversationId = selectedIdRef.current;
    if (conversationId) void loadLatestMessagesRef.current(conversationId, true);
  }, [readyGeneration, clearTyping]);

  // ---- live WS events ----
  useEffect(() => {
    return subscribe((event) => {
      switch (event.type) {
        case 'dm.message.created': {
          const message = event.message;
          const conversationId = message.conversation_id;
          const peerMessage = message.author_id !== userIdRef.current;
          const duplicate = seenCreatedRef.current.has(message.id);
          const exists = conversationsRef.current.some((item) => item.id === conversationId);
          const viewingNow = activeRef.current && selectedIdRef.current === conversationId && canReadNow();
          if (selectedIdRef.current === conversationId) applyMessageToHistory(message);
          if (!exists) {
            void loadConversationsRef.current(true);
          } else if (!duplicate) {
            applyCreatedToConversations(message, viewingNow);
          }
          if (peerMessage && selectedIdRef.current === conversationId) clearTyping();
          if (duplicate) return;
          markSeenCreated(message.id);
          if (!peerMessage) return;
          if (viewingNow && exists) {
            scheduleRead(conversationId, message.id, 200);
          } else if (message.deleted_at === null && message.content !== null) {
            playSound('message.received');
          }
          return;
        }
        case 'dm.message.updated': {
          const message = event.message;
          const knownConversation = conversationsRef.current.some((item) => item.id === message.conversation_id);
          if (!knownConversation) void loadConversationsRef.current(true);
          else applyUpdatedToConversations(message);
          if (selectedIdRef.current === message.conversation_id) {
            if (messagesRef.current.some((item) => item.id === message.id)) applyMessageToHistory(message);
            else void loadLatestMessagesRef.current(message.conversation_id, true);
          }
          return;
        }
        case 'dm.message.deleted': {
          const { id, conversationId, deletedAt } = event;
          const knownConversation = conversationsRef.current.some((item) => item.id === conversationId);
          if (!knownConversation) void loadConversationsRef.current(true);
          else applyDeletedToConversations(conversationId, id, deletedAt);
          if (selectedIdRef.current === conversationId) {
            const knownMessage = messagesRef.current.some((item) => item.id === id);
            if (knownMessage) tombstoneHistoryMessage(id, deletedAt);
            else void loadLatestMessagesRef.current(conversationId, true);
          }
          return;
        }
        case 'dm.typing.started': {
          const { conversationId, userId: typerId } = event;
          if (typerId === userIdRef.current) return;
          if (conversationId !== selectedIdRef.current) return;
          const conversation = conversationsRef.current.find((item) => item.id === conversationId);
          if (!conversation || conversation.peer.id !== typerId) return;
          setTyping({ conversationId, userId: typerId });
          if (typingTimerRef.current !== null) window.clearTimeout(typingTimerRef.current);
          typingTimerRef.current = window.setTimeout(() => {
            typingTimerRef.current = null;
            if (mountedRef.current) setTyping(null);
          }, TYPING_VISIBLE_MS);
          return;
        }
        default:
          return;
      }
    });
  }, [
    subscribe,
    applyCreatedToConversations,
    applyDeletedToConversations,
    applyMessageToHistory,
    applyUpdatedToConversations,
    clearTyping,
    markSeenCreated,
    scheduleRead,
    tombstoneHistoryMessage,
  ]);

  // ---- read markers while actively viewing ----
  useEffect(() => {
    if (!active || !selectedId || messagesStatus !== 'ready') return;
    if (!canReadNow()) return;
    const newest = messages.length > 0 ? messages[messages.length - 1] : null;
    if (!newest) return;
    scheduleRead(selectedId, newest.id, READ_DEBOUNCE_MS);
  }, [active, selectedId, messagesStatus, messages, scheduleRead]);

  // Reconcile unread after list refetch/reconnect while actively viewing.
  useEffect(() => {
    if (!active || !selectedId || listStatus !== 'ready' || messagesStatus !== 'ready') return;
    if (!canReadNow()) return;
    const newest = messagesRef.current.length > 0 ? messagesRef.current[messagesRef.current.length - 1] : null;
    if (!newest) return;
    scheduleRead(selectedId, newest.id, READ_DEBOUNCE_MS);
  }, [active, selectedId, listStatus, messagesStatus, conversations, scheduleRead]);

  // Returning to the tab / window while viewing the active conversation marks read.
  useEffect(() => {
    if (typeof window === 'undefined' || typeof document === 'undefined') return;
    const maybeMark = (): void => {
      if (!canReadNow()) return;
      if (!activeRef.current) return;
      const conversationId = selectedIdRef.current;
      if (!conversationId) return;
      if (messagesStatusRef.current !== 'ready') return;
      const list = messagesRef.current;
      const newest = list.length > 0 ? list[list.length - 1] : null;
      if (!newest) return;
      scheduleRead(conversationId, newest.id, 80);
    };
    const handleVisibility = (): void => {
      if (document.visibilityState === 'visible') maybeMark();
    };
    window.addEventListener('focus', maybeMark);
    document.addEventListener('visibilitychange', handleVisibility);
    return () => {
      window.removeEventListener('focus', maybeMark);
      document.removeEventListener('visibilitychange', handleVisibility);
    };
  }, [scheduleRead]);

  // ---- cooldown countdown ----
  useEffect(() => {
    if (cooldownUntil === null) return;
    const tick = (): void => {
      const now = Date.now();
      setClockNow(now);
      if (now >= cooldownUntil) {
        cooldownUntilRef.current = null;
        setCooldownUntil(null);
        setSendError((current) => (current && current.cooldownSecs !== null ? null : current));
      }
    };
    tick();
    const timer = window.setInterval(tick, 250);
    return () => window.clearInterval(timer);
  }, [cooldownUntil]);

  const selectedConversation = useMemo(
    () => conversations.find((item) => item.id === selectedId) ?? null,
    [conversations, selectedId],
  );

  const unreadTotal = useMemo(
    () => conversations.reduce((sum, item) => sum + Math.max(0, item.unread_count), 0),
    [conversations],
  );

  const cooldownRemaining =
    cooldownUntil === null ? 0 : Math.max(0, Math.ceil((cooldownUntil - clockNow) / 1000));
  const cooldownActive = cooldownUntil !== null && cooldownRemaining > 0;
  const resolvedSendError: DmSendErrorCopy | null =
    sendError && sendError.cooldownSecs !== null
      ? {
          ...sendError,
          message: dmRateLimitMessage(cooldownRemaining > 0 ? cooldownRemaining : sendError.cooldownSecs),
        }
      : sendError;

  const typingName =
    typing &&
    selectedConversation &&
    typing.conversationId === selectedConversation.id &&
    typing.userId === selectedConversation.peer.id
      ? selectedConversation.peer.display_name
      : null;

  return {
    conversations,
    listStatus,
    listError,
    unreadTotal,
    retryList,
    selectedId,
    selectedConversation,
    selectConversation,
    startConversation,
    messages,
    messagesStatus,
    messagesError,
    nextBefore,
    loadingOlder,
    olderError,
    retryMessages,
    loadOlder,
    refreshLatest: loadLatestMessages,
    editMessage,
    deleteMessage,
    markMessageGone,
    sending,
    sendError: resolvedSendError,
    sendMessage,
    cooldownActive,
    cooldownRemaining,
    notifyTyping,
    typingName,
  };
}

export type DmsController = ReturnType<typeof useDms>;
