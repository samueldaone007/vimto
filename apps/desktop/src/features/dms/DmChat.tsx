// DmChat — one 1:1 conversation: peer header, editorial message ledger with
// day dividers/grouping, Load older pagination, empty "Say hi" state, own
// edit/delete + tombstones, typing indicator, inline send errors/countdown and
// the Modern Cordial composer. Compact uses the same chat styling as channels.

import {
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type UIEvent,
} from 'react';
import type { PublicUser } from '../../lib/auth-api';
import { describeDmHistoryFailure, type DirectMessage } from '../../lib/dms-api';
import { Alert } from '../../components/Alert';
import { Avatar } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { ConfirmDialog } from '../../components/ConfirmDialog';
import { EmptyState } from '../../components/EmptyState';
import { ErrorState } from '../../components/ErrorState';
import { Icon } from '../../components/Icon';
import { DateDivider, localDateKey } from '../chat/DateDivider';
import { MessageComposer } from '../chat/MessageComposer';
import { TypingIndicator, type TypingUser } from '../chat/TypingIndicator';
import { useRealtime } from '../realtime/RealtimeProvider';
import { DmMessageRow } from './DmMessageRow';
import type { DmsController, DmHistoryStatus } from './useDms';

const NEAR_BOTTOM_PX = 80;
const GROUP_WINDOW_MS = 7 * 60 * 1000;

type LedgerItem =
  | { kind: 'divider'; key: string; date: string }
  | { kind: 'message'; key: string; message: DirectMessage; grouped: boolean };

function compareIds(a: string, b: string): number {
  if (a < b) return -1;
  if (a > b) return 1;
  return 0;
}

function buildItems(messages: DirectMessage[]): LedgerItem[] {
  const items: LedgerItem[] = [];
  let previous: DirectMessage | null = null;
  let previousDayKey: string | null = null;
  for (const message of messages) {
    const dayKey = localDateKey(message.created_at);
    if (dayKey !== previousDayKey) {
      items.push({ kind: 'divider', key: `divider-${dayKey}-${message.id}`, date: message.created_at });
      previousDayKey = dayKey;
      previous = null;
    }
    let grouped = false;
    if (previous && previousDayKey === dayKey) {
      const prevTime = new Date(previous.created_at).getTime();
      const currTime = new Date(message.created_at).getTime();
      const delta = currTime - prevTime;
      grouped =
        previous.author_id === message.author_id &&
        previous.deleted_at === null &&
        message.deleted_at === null &&
        Number.isFinite(delta) &&
        delta >= 0 &&
        delta < GROUP_WINDOW_MS;
    }
    items.push({ kind: 'message', key: message.id, message, grouped });
    previous = message;
  }
  return items;
}

interface DmMessageLedgerProps {
  conversationId: string;
  peerName: string;
  peerUsername: string;
  messages: DirectMessage[];
  status: DmHistoryStatus;
  error: unknown;
  nextBefore: string | null;
  loadingOlder: boolean;
  olderError: unknown | null;
  currentUserId: string;
  scrollToBottomSignal: number;
  onRetry: () => void;
  onLoadOlder: () => Promise<void>;
  onEdit: (messageId: string, content: string) => Promise<void>;
  onRequestDelete: (message: DirectMessage) => void;
  onTombstoned: (messageId: string, notice?: string) => void;
}

function DmMessageLedger({
  conversationId,
  peerName,
  peerUsername,
  messages,
  status,
  error,
  nextBefore,
  loadingOlder,
  olderError,
  currentUserId,
  scrollToBottomSignal,
  onRetry,
  onLoadOlder,
  onEdit,
  onRequestDelete,
  onTombstoned,
}: DmMessageLedgerProps) {
  const scrollRef = useRef<HTMLDivElement | null>(null);
  const [showNewPill, setShowNewPill] = useState(false);
  const nearBottomRef = useRef(true);
  const initialScrollDoneRef = useRef(false);
  const prevLastIdRef = useRef<string | null>(null);
  const anchorRef = useRef<{ height: number; top: number } | null>(null);
  const lastAutoCursorRef = useRef<string | null>(null);
  const lastSignalRef = useRef(scrollToBottomSignal);
  const loadOlderRef = useRef(onLoadOlder);
  loadOlderRef.current = onLoadOlder;

  const items = useMemo(() => buildItems(messages), [messages]);
  const lastMessageId = messages.length > 0 ? (messages[messages.length - 1]?.id ?? null) : null;

  function isNearBottom(el: HTMLElement): boolean {
    return el.scrollHeight - el.scrollTop - el.clientHeight <= NEAR_BOTTOM_PX;
  }

  function scrollToBottom(smooth: boolean): void {
    const el = scrollRef.current;
    if (!el) return;
    const reduceMotion =
      typeof window.matchMedia === 'function' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (smooth && !reduceMotion) el.scrollTo({ top: el.scrollHeight, behavior: 'smooth' });
    else el.scrollTop = el.scrollHeight;
    nearBottomRef.current = true;
    setShowNewPill(false);
  }

  function triggerLoadOlder(): void {
    if (loadingOlder || !nextBefore) return;
    const el = scrollRef.current;
    if (el) anchorRef.current = { height: el.scrollHeight, top: el.scrollTop };
    lastAutoCursorRef.current = nextBefore;
    void loadOlderRef.current();
  }

  useEffect(() => {
    initialScrollDoneRef.current = false;
    prevLastIdRef.current = null;
    anchorRef.current = null;
    lastAutoCursorRef.current = null;
    nearBottomRef.current = true;
    setShowNewPill(false);
  }, [conversationId]);

  useLayoutEffect(() => {
    const el = scrollRef.current;
    if (!el || status !== 'ready') return;
    if (!initialScrollDoneRef.current) {
      initialScrollDoneRef.current = true;
      prevLastIdRef.current = lastMessageId;
      scrollToBottom(false);
      return;
    }
    if (anchorRef.current) {
      const anchor = anchorRef.current;
      anchorRef.current = null;
      el.scrollTop = el.scrollHeight - anchor.height + anchor.top;
      prevLastIdRef.current = lastMessageId;
      nearBottomRef.current = isNearBottom(el);
      if (nearBottomRef.current) setShowNewPill(false);
      return;
    }
    const prevLast = prevLastIdRef.current;
    prevLastIdRef.current = lastMessageId;
    if (!lastMessageId || lastMessageId === prevLast) return;
    const isNewer = prevLast === null ? messages.length === 1 : compareIds(lastMessageId, prevLast) > 0;
    if (!isNewer) return;
    if (nearBottomRef.current) scrollToBottom(false);
    else setShowNewPill(true);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [messages, status, lastMessageId, conversationId]);

  useEffect(() => {
    if (loadingOlder || !anchorRef.current) return;
    const timer = window.setTimeout(() => {
      anchorRef.current = null;
    }, 0);
    return () => window.clearTimeout(timer);
  }, [loadingOlder]);

  useEffect(() => {
    if (scrollToBottomSignal === lastSignalRef.current) return;
    lastSignalRef.current = scrollToBottomSignal;
    if (scrollToBottomSignal > 0) scrollToBottom(false);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [scrollToBottomSignal]);

  function handleScroll(event: UIEvent<HTMLDivElement>): void {
    const el = event.currentTarget;
    const near = isNearBottom(el);
    nearBottomRef.current = near;
    if (near) setShowNewPill(false);
    if (
      el.scrollTop < 80 &&
      nextBefore &&
      !loadingOlder &&
      status === 'ready' &&
      lastAutoCursorRef.current !== nextBefore
    ) {
      triggerLoadOlder();
    }
  }

  const showEmpty = status === 'ready' && messages.length === 0;

  return (
    <div className="chat__stage">
      <div
        ref={scrollRef}
        className={`message-ledger${showEmpty ? ' message-ledger--empty' : ''}`}
        onScroll={handleScroll}
        tabIndex={status === 'ready' && messages.length > 0 ? 0 : undefined}
        aria-label={`Messages with ${peerName}`}
      >
        {status === 'loading' ? (
          <div className="message-skeleton" role="status" aria-live="polite">
            <span className="visually-hidden">Loading messages…</span>
            {[0, 1, 2, 3, 4, 5].map((row) => (
              <div key={row} className="message-skeleton__row" aria-hidden="true">
                <span className="skeleton message-skeleton__avatar" />
                <div className="message-skeleton__lines">
                  <span className="skeleton message-skeleton__name" />
                  <span className="skeleton skeleton--line" style={{ width: `${72 - (row % 3) * 14}%` }} />
                </div>
              </div>
            ))}
          </div>
        ) : null}

        {status === 'error' ? (
          <div className="message-ledger__state">
            <ErrorState {...describeDmHistoryFailure(error)} onRetry={onRetry} />
          </div>
        ) : null}

        {showEmpty ? (
          <div className="message-ledger__state message-ledger__state--empty">
            <EmptyState
              title={`Say hi to ${peerName}.`}
              body={`This is the start of your direct messages with @${peerUsername}.`}
              headingLevel={2}
            />
          </div>
        ) : null}

        {status === 'ready' && messages.length > 0 ? (
          <div className="message-ledger__inner">
            <div className="message-ledger__older">
              {loadingOlder ? (
                <div className="message-ledger__older-status" role="status" aria-live="polite">
                  <Icon name="loader-circle" size={16} className="spinner" />
                  <span>Loading older messages…</span>
                </div>
              ) : null}
              {olderError ? (
                <Alert tone="danger" icon="triangle-alert" role="alert" className="message-ledger__older-error">
                  <p>We couldn&apos;t load older messages.</p>
                  <Button
                    type="button"
                    variant="ghost"
                    size="sm"
                    iconLeft="rotate-cw"
                    onClick={() => void onLoadOlder()}
                  >
                    Try again
                  </Button>
                </Alert>
              ) : null}
              {nextBefore && !loadingOlder && !olderError ? (
                <button type="button" className="message-ledger__load-older" onClick={triggerLoadOlder}>
                  Load older messages
                </button>
              ) : null}
              {!nextBefore && !loadingOlder ? (
                <p className="message-ledger__beginning">Beginning of conversation</p>
              ) : null}
            </div>

            <ol className="message-list" aria-label={`Message history with ${peerName}`}>
              {items.map((item) =>
                item.kind === 'divider' ? (
                  <li key={item.key} className="message-list__divider-item">
                    <DateDivider date={item.date} />
                  </li>
                ) : (
                  <DmMessageRow
                    key={item.key}
                    message={item.message}
                    isOwn={item.message.author_id === currentUserId}
                    grouped={item.grouped}
                    peerName={peerName}
                    onEdit={onEdit}
                    onRequestDelete={onRequestDelete}
                    onTombstoned={onTombstoned}
                  />
                ),
              )}
            </ol>
          </div>
        ) : null}
      </div>

      {showNewPill ? (
        <button type="button" className="new-messages-btn" onClick={() => scrollToBottom(true)}>
          <Icon name="arrow-down" size={16} />
          <span>New messages</span>
        </button>
      ) : null}
    </div>
  );
}

export interface DmChatProps {
  dms: DmsController;
  currentUser: PublicUser;
  compact?: boolean;
}

export function DmChat({ dms, currentUser, compact = false }: DmChatProps) {
  const { status: realtimeStatus, browserOnline } = useRealtime();
  const conversation = dms.selectedConversation;
  const selectedId = dms.selectedId;

  const [draft, setDraft] = useState('');
  const draftRef = useRef(draft);
  draftRef.current = draft;
  const [scrollSignal, setScrollSignal] = useState(0);

  const [deleteTarget, setDeleteTarget] = useState<DirectMessage | null>(null);
  const [deleteBusy, setDeleteBusy] = useState(false);
  const [deleteError, setDeleteError] = useState<string | null>(null);

  const typingUsers: TypingUser[] = useMemo(
    () => (dms.typingName ? [{ id: 'dm-typing-peer', displayName: dms.typingName }] : []),
    [dms.typingName],
  );

  if (!conversation) {
    if (!selectedId) return null;
    return (
      <div className={compact ? 'dm-chat dm-chat--compact dm-chat--unavailable' : 'dm-chat dm-chat--unavailable'}>
        <div className="dm-placeholder">
          <ErrorState
            tone="error"
            overline="Unavailable"
            title="This conversation is no longer available."
            body="It may have been removed, or you no longer have access."
            onRetry={dms.retryList}
          />
        </div>
      </div>
    );
  }

  const peer = conversation.peer;
  const disabledReason: 'offline' | 'reconnecting' | null = !browserOnline
    ? 'offline'
    : realtimeStatus !== 'connected'
      ? 'reconnecting'
      : null;

  function updateDraft(next: string): void {
    setDraft(next);
    draftRef.current = next;
  }

  async function handleSend(): Promise<void> {
    if (dms.sending || disabledReason !== null || dms.cooldownActive) return;
    const raw = draftRef.current;
    if (raw.trim().length === 0) return;
    const ok = await dms.sendMessage(raw);
    if (ok) {
      updateDraft('');
      setScrollSignal((value) => value + 1);
    }
  }

  async function confirmDelete(): Promise<void> {
    if (!deleteTarget || deleteBusy) return;
    setDeleteBusy(true);
    setDeleteError(null);
    try {
      const result = await dms.deleteMessage(deleteTarget.id);
      if (result.ok) {
        setDeleteTarget(null);
      } else {
        setDeleteError(result.message ?? "Couldn't delete the message. Try again.");
      }
    } finally {
      setDeleteBusy(false);
    }
  }

  return (
    <>
      <div className={compact ? 'dm-chat dm-chat--compact' : 'dm-chat'}>
        <header className="dm-chat__header">
          <Avatar name={peer.display_name} url={peer.avatar_url} size="md" />
          <div className="dm-chat__peer">
            <h1 className="dm-chat__name" title={peer.display_name}>
              {peer.display_name}
            </h1>
            <span className="dm-chat__username type-mono" title={`@${peer.username}`}>
              @{peer.username}
            </span>
          </div>
        </header>

        <div className={compact ? 'chat chat--compact dm-chat__body' : 'chat dm-chat__body'}>
          <DmMessageLedger
            conversationId={conversation.id}
            peerName={peer.display_name}
            peerUsername={peer.username}
            messages={dms.messages}
            status={dms.messagesStatus}
            error={dms.messagesError}
            nextBefore={dms.nextBefore}
            loadingOlder={dms.loadingOlder}
            olderError={dms.olderError}
            currentUserId={currentUser.id}
            scrollToBottomSignal={scrollSignal}
            onRetry={dms.retryMessages}
            onLoadOlder={dms.loadOlder}
            onEdit={dms.editMessage}
            onRequestDelete={(message) => {
              setDeleteError(null);
              setDeleteTarget(message);
            }}
            onTombstoned={dms.markMessageGone}
          />

          <div className="chat__composer-region">
            {dms.sendError ? (
              <Alert
                tone={dms.sendError.tone}
                icon={dms.sendError.icon}
                role="alert"
                className="chat__alert"
              >
                <p>{dms.sendError.message}</p>
              </Alert>
            ) : null}
            <TypingIndicator users={typingUsers} />
            <MessageComposer
              channelName={peer.display_name}
              formLabel={`Message ${peer.display_name}`}
              fieldLabel={`Message ${peer.display_name}`}
              placeholder={`Message ${peer.display_name}…`}
              value={draft}
              onChange={updateDraft}
              onSend={() => void handleSend()}
              onTyping={dms.notifyTyping}
              sending={dms.sending}
              disabledReason={disabledReason}
              cooldownActive={dms.cooldownActive}
            />
          </div>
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
