// TextChannelView — live message ledger + composer for a text channel.
// Composes useMessages (history/pagination/live events), members (role badges
// + typing display names), typing throttle/indicator, read-marker debouncing,
// send with 429 countdown, inline edit, tombstone delete confirm, and the
// offline/reconnecting read-only state.

import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import type { Channel, Community, Role } from '../../lib/communities-api';
import { listMembers } from '../../lib/communities-api';
import type { Message } from '../../lib/messages-api';
import { deleteMessage, editMessage, sendMessage } from '../../lib/messages-api';
import { Alert } from '../../components/Alert';
import { ConfirmDialog } from '../../components/ConfirmDialog';
import { ConnectionBanner } from '../../components/ConnectionBanner';
import { isSessionExpiredError } from '../auth/error-copy';
import {
  describeDeleteMessageError,
  describeSendMessageError,
  sendRateLimitMessage,
} from '../auth/error-copy';
import { useAuth } from '../auth/AuthProvider';
import { useRealtime } from '../realtime/RealtimeProvider';
import { MessageComposer } from './MessageComposer';
import { MessageLedger } from './MessageLedger';
import { TypingIndicator, type TypingUser } from './TypingIndicator';
import { useMessages } from './useMessages';
import type { WorkspaceController } from '../communities/useWorkspace';

export interface TextChannelViewProps {
  workspace: WorkspaceController;
  community: Community;
  channel: Channel;
  compact?: boolean;
  voiceBar?: ReactNode;
  initialDraft: string;
  onDraftChange: (value: string) => void;
}

const TYPING_TTL_MS = 5000;
const TYPING_THROTTLE_MS = 2800;

export function TextChannelView({
  workspace,
  community,
  channel,
  compact = false,
  voiceBar,
  initialDraft,
  onDraftChange,
}: TextChannelViewProps) {
  const { state: authState } = useAuth();
  const currentUser = authState.status === 'authenticated' ? authState.user : null;
  const currentUserId = currentUser?.id ?? '';
  const {
    subscribe,
    sendTyping,
    status: realtimeStatus,
    browserOnline,
    readyGeneration,
  } = useRealtime();
  const { markChannelReadDebounced, memberSyncToken } = workspace;

  const {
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
  } = useMessages(channel.id);

  // ---- members (role badges + typing display names) ----
  const [members, setMembers] = useState<Array<{ user: { id: string; display_name: string }; role: Role }>>([]);
  useEffect(() => {
    const controller = new AbortController();
    listMembers(community.id, controller.signal).then(
      (list) => setMembers(list),
      () => {
        /* role badges/names are supplementary; ignore transient failures */
      },
    );
    return () => controller.abort();
  }, [community.id, memberSyncToken]);

  const roleByUserId = useMemo(() => {
    const map = new Map<string, Role>();
    const names = new Map<string, string>();
    for (const member of members) {
      map.set(member.user.id, member.role);
      names.set(member.user.id, member.user.display_name);
    }
    return { roles: map, names };
  }, [members]);

  // ---- typing indicator ----
  const [typingMap, setTypingMap] = useState<Record<string, number>>({});
  const lastReadyGenRef = useRef(readyGeneration);
  useEffect(() => {
    if (lastReadyGenRef.current === readyGeneration) return;
    lastReadyGenRef.current = readyGeneration;
    setTypingMap({});
  }, [readyGeneration]);

  useEffect(() => {
    return subscribe((event) => {
      if (event.type !== 'typing.started') return;
      if (event.channelId !== channel.id) return;
      if (event.userId === currentUserId) return;
      const expires = Date.now() + TYPING_TTL_MS;
      setTypingMap((previous) => ({ ...previous, [event.userId]: expires }));
    });
  }, [subscribe, channel.id, currentUserId]);

  useEffect(() => {
    if (Object.keys(typingMap).length === 0) return;
    const timer = window.setInterval(() => {
      const now = Date.now();
      setTypingMap((previous) => {
        let changed = false;
        const next: Record<string, number> = {};
        for (const [userId, expires] of Object.entries(previous)) {
          if (expires > now) next[userId] = expires;
          else changed = true;
        }
        return changed ? next : previous;
      });
    }, 500);
    return () => window.clearInterval(timer);
  }, [typingMap]);

  const typingUsers: TypingUser[] = useMemo(() => {
    const now = Date.now();
    return Object.entries(typingMap)
      .filter(([userId, expires]) => expires > now && userId !== currentUserId)
      .map(([userId]) => ({ id: userId, displayName: roleByUserId.names.get(userId) ?? 'Someone' }));
  }, [typingMap, currentUserId, roleByUserId.names]);

  // ---- typing.start throttle (leading + trailing, <= 1 per ~2.8 s) ----
  const lastTypingSentRef = useRef(0);
  const lastKeystrokeRef = useRef(0);
  const trailingTypingTimerRef = useRef<number | null>(null);
  const sendTypingRef = useRef(sendTyping);
  sendTypingRef.current = sendTyping;
  const channelIdRef = useRef(channel.id);
  channelIdRef.current = channel.id;

  useEffect(() => {
    return () => {
      if (trailingTypingTimerRef.current !== null) {
        window.clearTimeout(trailingTypingTimerRef.current);
        trailingTypingTimerRef.current = null;
      }
    };
  }, []);

  const handleTyping = useCallback((): void => {
    const now = Date.now();
    lastKeystrokeRef.current = now;
    if (realtimeStatus !== 'connected') return;
    const elapsed = now - lastTypingSentRef.current;
    if (elapsed >= TYPING_THROTTLE_MS) {
      lastTypingSentRef.current = now;
      sendTypingRef.current(channelIdRef.current);
      return;
    }
    if (trailingTypingTimerRef.current === null) {
      trailingTypingTimerRef.current = window.setTimeout(
        () => {
          trailingTypingTimerRef.current = null;
          if (Date.now() - lastKeystrokeRef.current > 4000) return;
          lastTypingSentRef.current = Date.now();
          sendTypingRef.current(channelIdRef.current);
        },
        TYPING_THROTTLE_MS - elapsed,
      );
    }
  }, [realtimeStatus]);

  // ---- composer draft + send ----
  const [draft, setDraft] = useState(initialDraft);
  const draftRef = useRef(draft);
  draftRef.current = draft;
  const [sending, setSending] = useState(false);
  const [sendAlert, setSendAlert] = useState<ReturnType<typeof describeSendMessageError> | null>(null);
  const [cooldownUntil, setCooldownUntil] = useState<number | null>(null);
  const [clockNow, setClockNow] = useState<number>(() => Date.now());
  const [scrollSignal, setScrollSignal] = useState(0);

  const cooldownActive = cooldownUntil !== null;
  const cooldownRemaining = cooldownUntil === null ? 0 : Math.max(0, Math.ceil((cooldownUntil - clockNow) / 1000));

  useEffect(() => {
    if (cooldownUntil === null) return;
    const tick = (): void => setClockNow(Date.now());
    tick();
    const timer = window.setInterval(tick, 1000);
    return () => window.clearInterval(timer);
  }, [cooldownUntil]);

  useEffect(() => {
    if (cooldownUntil === null || cooldownRemaining > 0) return;
    setCooldownUntil(null);
    setSendAlert((current) => (current && current.icon === 'clock' ? null : current));
  }, [cooldownUntil, cooldownRemaining]);

  const displayAlert = sendAlert && sendAlert.icon === 'clock' && cooldownRemaining > 0
    ? { ...sendAlert, message: sendRateLimitMessage(cooldownRemaining) }
    : sendAlert;

  function updateDraft(next: string): void {
    setDraft(next);
    draftRef.current = next;
    onDraftChange(next);
    if (sendAlert && sendAlert.icon !== 'clock') setSendAlert(null);
  }

  const disabledReason: 'offline' | 'reconnecting' | null = !browserOnline
    ? 'offline'
    : realtimeStatus !== 'connected'
      ? 'reconnecting'
      : null;

  async function handleSend(): Promise<void> {
    if (sending || disabledReason !== null) return;
    if (cooldownUntil !== null && cooldownRemaining > 0) return;
    const raw = draftRef.current;
    if (raw.trim().length === 0) return;
    setSending(true);
    setSendAlert(null);
    try {
      const created = await sendMessage(channel.id, raw);
      upsertMessage(created);
      updateDraft('');
      setScrollSignal((value) => value + 1);
      lastTypingSentRef.current = 0;
    } catch (err) {
      if (isSessionExpiredError(err)) return;
      const copy = describeSendMessageError(err);
      if (copy.cooldownSecs !== null && copy.cooldownSecs > 0) {
        setClockNow(Date.now());
        setCooldownUntil(Date.now() + copy.cooldownSecs * 1000);
      }
      setSendAlert(copy);
      if (copy.channelGone) workspace.retryChannels();
    } finally {
      setSending(false);
    }
  }

  // ---- edit / delete ----
  const [deleteTarget, setDeleteTarget] = useState<Message | null>(null);
  const [deleteBusy, setDeleteBusy] = useState(false);
  const [deleteError, setDeleteError] = useState<string | null>(null);

  async function handleEdit(messageId: string, content: string): Promise<void> {
    const updated = await editMessage(messageId, content);
    upsertMessage(updated);
  }

  const handleTombstoned = useCallback(
    (messageId: string): void => {
      tombstoneMessage(messageId);
      void refreshLatest();
    },
    [tombstoneMessage, refreshLatest],
  );

  function requestDelete(message: Message): void {
    setDeleteError(null);
    setDeleteTarget(message);
  }

  async function confirmDelete(): Promise<void> {
    if (!deleteTarget || deleteBusy) return;
    setDeleteBusy(true);
    setDeleteError(null);
    try {
      const updated = await deleteMessage(deleteTarget.id);
      upsertMessage(updated);
      setDeleteTarget(null);
    } catch (err) {
      if (isSessionExpiredError(err)) return;
      setDeleteError(describeDeleteMessageError(err));
    } finally {
      setDeleteBusy(false);
    }
  }

  // ---- read markers (debounced in the workspace) ----
  const newestMessageId = messages.length > 0 ? (messages[messages.length - 1]?.id ?? null) : null;
  const newestIdRef = useRef<string | null>(null);
  newestIdRef.current = newestMessageId;
  const newestByIdRef = useRef(newestMessageId);
  newestByIdRef.current = newestMessageId;
  const nearBottomRef = useRef(true);
  const [nearBottom, setNearBottom] = useState(true);
  const lastSeenIdRef = useRef<string | null>(null);

  const handleNearBottomChange = useCallback(
    (near: boolean): void => {
      nearBottomRef.current = near;
      setNearBottom(near);
    },
    [],
  );

  useEffect(() => {
    if (status !== 'ready' || !newestByIdRef.current || !nearBottom) return;
    if (typeof document !== 'undefined' && document.visibilityState === 'hidden') return;
    lastSeenIdRef.current = newestByIdRef.current;
    markChannelReadDebounced(channel.id, newestByIdRef.current);
  }, [channel.id, newestByIdRef, nearBottom, status, markChannelReadDebounced, messages]);

  // Return to the tab/window while at the bottom → mark the newest message read.
  useEffect(() => {
    if (typeof window === 'undefined') return;
    const maybeMark = (): void => {
      if (document.visibilityState === 'hidden') return;
      if (!nearBottomRef.current) return;
      const newest = newestIdRef.current;
      if (!newest) return;
      lastSeenIdRef.current = newest;
      markChannelReadDebounced(channel.id, newest);
    };
    window.addEventListener('focus', maybeMark);
    document.addEventListener('visibilitychange', maybeMark);
    return () => {
      window.removeEventListener('focus', maybeMark);
      document.removeEventListener('visibilitychange', maybeMark);
    };
  }, [channel.id, markChannelReadDebounced]);

  // Switching away / closing the channel marks the latest message the user saw.
  useEffect(() => {
    return () => {
      if (lastSeenIdRef.current) markChannelReadDebounced(channel.id, lastSeenIdRef.current);
    };
  }, [channel.id, markChannelReadDebounced]);

  const canManage = community.role === 'owner' || community.role === 'admin';

  return (
    <>
      <ConnectionBanner />
      <div className={compact ? 'chat chat--compact' : 'chat'}>
        <MessageLedger
          channelId={channel.id}
          channelName={channel.name}
          messages={messages}
          status={status}
          error={error}
          nextBefore={nextBefore}
          loadingOlder={loadingOlder}
          olderError={olderError}
          onRetry={retry}
          onLoadOlder={loadOlder}
          onEdit={handleEdit}
          onRequestDelete={requestDelete}
          onTombstoned={handleTombstoned}
          currentUserId={currentUserId}
          canManage={canManage}
          roleByUserId={roleByUserId.roles}
          scrollToBottomSignal={scrollSignal}
          onNearBottomChange={handleNearBottomChange}
        />

        <div className="chat__composer-region">
          {voiceBar ? <div className="chat__voice-slot">{voiceBar}</div> : null}
          {displayAlert ? (
            <Alert tone={displayAlert.tone} icon={displayAlert.icon} role="alert" className="chat__alert">
              <p>{displayAlert.message}</p>
            </Alert>
          ) : null}
          <TypingIndicator users={typingUsers} />
          <MessageComposer
            channelName={channel.name}
            value={draft}
            onChange={updateDraft}
            onSend={() => void handleSend()}
            onTyping={handleTyping}
            sending={sending}
            disabledReason={disabledReason}
            cooldownActive={cooldownActive && cooldownRemaining > 0}
          />
        </div>
      </div>

      <ConfirmDialog
        open={deleteTarget !== null}
        title="Delete message?"
        body="This can't be undone."
        confirmLabel="Delete"
        loadingLabel="Deleting…"
        icon="trash-2"
        busy={deleteBusy}
        error={deleteError}
        onCancel={() => {
          if (deleteBusy) return;
          setDeleteTarget(null);
          setDeleteError(null);
        }}
        onConfirm={() => void confirmDelete()}
      />
    </>
  );
}
