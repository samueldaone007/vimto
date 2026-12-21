// MessageLedger — the Cordial Press chat ledger for one text channel.
// Chronological oldest→newest, date dividers, author grouping (same author
// within 7 minutes on the same day, broken by tombstones/dividers), loading
// skeleton, empty channel state, history error + Retry, "Load older" button and
// auto-load on scroll-to-top with scroll-position preservation, and a floating
// rectangular "New messages" jump stamp when a live message arrives while the
// user is scrolled up (> 80 px from the bottom).

import {
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type UIEvent,
} from 'react';
import type { Message } from '../../lib/messages-api';
import type { Role } from '../../lib/communities-api';
import { Alert } from '../../components/Alert';
import { Button } from '../../components/Button';
import { EmptyState } from '../../components/EmptyState';
import { ErrorState } from '../../components/ErrorState';
import { Icon } from '../../components/Icon';
import { MessageRow } from '../../components/MessageRow';
import { describeMessagesLoadError } from '../auth/error-copy';
import { DateDivider, localDateKey } from './DateDivider';
import type { MessagesStatus } from './useMessages';

const NEAR_BOTTOM_PX = 80;
const GROUP_WINDOW_MS = 7 * 60 * 1000;

type LedgerItem =
  | { kind: 'divider'; key: string; date: string }
  | { kind: 'message'; key: string; message: Message; grouped: boolean };

function compareIds(a: string, b: string): number {
  if (a < b) return -1;
  if (a > b) return 1;
  return 0;
}

function buildItems(messages: Message[]): LedgerItem[] {
  const items: LedgerItem[] = [];
  let previous: Message | null = null;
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

export interface MessageLedgerProps {
  channelId: string;
  channelName: string;
  messages: Message[];
  status: MessagesStatus;
  error: unknown;
  nextBefore: string | null;
  loadingOlder: boolean;
  olderError: unknown | null;
  onRetry: () => void;
  onLoadOlder: () => Promise<void>;
  onEdit: (messageId: string, content: string) => Promise<void>;
  onRequestDelete: (message: Message) => void;
  onTombstoned: (messageId: string) => void;
  currentUserId: string;
  canManage: boolean;
  roleByUserId: Map<string, Role>;
  /** Increment to force a scroll to the newest message (own send success). */
  scrollToBottomSignal: number;
  onNearBottomChange?: (nearBottom: boolean) => void;
}

export function MessageLedger({
  channelId,
  channelName,
  messages,
  status,
  error,
  nextBefore,
  loadingOlder,
  olderError,
  onRetry,
  onLoadOlder,
  onEdit,
  onRequestDelete,
  onTombstoned,
  currentUserId,
  canManage,
  roleByUserId,
  scrollToBottomSignal,
  onNearBottomChange,
}: MessageLedgerProps) {
  const scrollRef = useRef<HTMLDivElement | null>(null);
  const [showNewPill, setShowNewPill] = useState(false);
  const nearBottomRef = useRef(true);
  const onNearBottomChangeRef = useRef(onNearBottomChange);
  onNearBottomChangeRef.current = onNearBottomChange;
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

  function reportNearBottom(near: boolean): void {
    nearBottomRef.current = near;
    onNearBottomChangeRef.current?.(near);
    if (near) setShowNewPill(false);
  }

  function scrollToBottom(smooth: boolean): void {
    const el = scrollRef.current;
    if (!el) return;
    const reduceMotion =
      typeof window.matchMedia === 'function' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (smooth && !reduceMotion) {
      el.scrollTo({ top: el.scrollHeight, behavior: 'smooth' });
    } else {
      el.scrollTop = el.scrollHeight;
    }
    nearBottomRef.current = true;
    onNearBottomChangeRef.current?.(true);
    setShowNewPill(false);
  }

  function triggerLoadOlder(): void {
    if (loadingOlder || !nextBefore) return;
    const el = scrollRef.current;
    if (el) anchorRef.current = { height: el.scrollHeight, top: el.scrollTop };
    lastAutoCursorRef.current = nextBefore;
    void loadOlderRef.current();
  }

  // Reset per channel (the component is keyed by channel id, but keep this
  // robust if a caller reuses the instance).
  useEffect(() => {
    initialScrollDoneRef.current = false;
    prevLastIdRef.current = null;
    anchorRef.current = null;
    lastAutoCursorRef.current = null;
    nearBottomRef.current = true;
    setShowNewPill(false);
  }, [channelId]);

  // First ready render: pin to the newest message. Later renders: restore the
  // anchor when older messages were prepended, otherwise decide whether a new
  // newest message should auto-scroll or raise the "New messages" button.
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
      reportNearBottom(isNearBottom(el));
      return;
    }

    const prevLast = prevLastIdRef.current;
    prevLastIdRef.current = lastMessageId;
    if (!lastMessageId) return;
    if (lastMessageId === prevLast) return;

    const isNewer = prevLast === null ? messages.length === 1 : compareIds(lastMessageId, prevLast) > 0;
    if (!isNewer) return;
    if (nearBottomRef.current) scrollToBottom(false);
    else setShowNewPill(true);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [messages, status, lastMessageId, channelId]);

  // If an older-page request failed without changing messages, release the anchor.
  useEffect(() => {
    if (loadingOlder || !anchorRef.current) return;
    const timer = window.setTimeout(() => {
      anchorRef.current = null;
    }, 0);
    return () => window.clearTimeout(timer);
  }, [loadingOlder]);

  // Own send success / explicit jump signal.
  useEffect(() => {
    if (scrollToBottomSignal === lastSignalRef.current) return;
    lastSignalRef.current = scrollToBottomSignal;
    if (scrollToBottomSignal > 0) scrollToBottom(false);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [scrollToBottomSignal]);

  function handleScroll(event: UIEvent<HTMLDivElement>): void {
    const el = event.currentTarget;
    reportNearBottom(isNearBottom(el));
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
        aria-label={`Messages in #${channelName}`}
      >
        {status === 'loading' ? (
          <div className="message-skeleton" role="status" aria-live="polite">
            <span className="visually-hidden">Loading messages…</span>
            {[0, 1, 2, 3, 4, 5].map((row) => (
              <div key={row} className="message-skeleton__row" aria-hidden="true">
                <span className="skeleton message-skeleton__time" />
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
            <ErrorState {...describeMessagesLoadError(error)} onRetry={onRetry} />
          </div>
        ) : null}

        {showEmpty ? (
          <div className="message-ledger__state message-ledger__state--empty">
            <EmptyState
              folio="First page"
              title={`This is the start of #${channelName}.`}
              body="Say hello — your first message will appear here."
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
                <p className="message-ledger__beginning type-overline">Beginning of #{channelName}</p>
              ) : null}
            </div>

            <ol className="message-list" aria-label={`Message history for #${channelName}`}>
              {items.map((item) =>
                item.kind === 'divider' ? (
                  <li key={item.key} className="message-list__divider-item">
                    <DateDivider date={item.date} />
                  </li>
                ) : (
                  <MessageRow
                    key={item.key}
                    message={item.message}
                    isOwn={item.message.author_id === currentUserId}
                    canManage={canManage}
                    authorRole={roleByUserId.get(item.message.author_id) ?? null}
                    grouped={item.grouped}
                    onEdit={onEdit}
                    onRequestDelete={onRequestDelete}
                    onTombstoned={onTombstoned}
                    channelName={channelName}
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
