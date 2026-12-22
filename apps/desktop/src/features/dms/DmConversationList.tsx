// DmConversationList — accessible conversation list for direct messages.
// Desktop: left pane inside the DM view. Compact: full-pane list (list → chat).
// Rows are buttons with aria-current; unread pills are capped visually at 99+
// and announced via the row label. No storage, tokens only.

import type { DirectConversation } from '../../lib/dms-api';
import { Avatar } from '../../components/Avatar';
import { EmptyState } from '../../components/EmptyState';
import { ErrorState } from '../../components/ErrorState';
import { describeDmListFailure } from '../../lib/dms-api';
import type { DmListStatus } from './useDms';

const timeFormatter = new Intl.DateTimeFormat(undefined, { hour: 'numeric', minute: '2-digit' });
const monthDayFormatter = new Intl.DateTimeFormat(undefined, { month: 'short', day: 'numeric' });
const fullDateFormatter = new Intl.DateTimeFormat(undefined, {
  weekday: 'long',
  year: 'numeric',
  month: 'long',
  day: 'numeric',
  hour: 'numeric',
  minute: '2-digit',
});

function formatConversationTime(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return '';
  const now = new Date();
  const sameDay =
    date.getFullYear() === now.getFullYear() &&
    date.getMonth() === now.getMonth() &&
    date.getDate() === now.getDate();
  if (sameDay) return timeFormatter.format(date);
  if (date.getFullYear() === now.getFullYear()) return monthDayFormatter.format(date);
  return `${monthDayFormatter.format(date)}, ${date.getFullYear()}`;
}

function formatFullDate(iso: string): string {
  const date = new Date(iso);
  return Number.isNaN(date.getTime()) ? iso : fullDateFormatter.format(date);
}

function capCount(value: number): string {
  return value > 99 ? '99+' : String(value);
}

export function dmPreviewText(conversation: DirectConversation, currentUserId: string): { text: string; muted: boolean } {
  const message = conversation.last_message;
  if (!message) return { text: 'No messages yet', muted: true };
  if (message.deleted_at !== null || message.content === null) {
    return { text: 'This message was deleted.', muted: true };
  }
  const collapsed = message.content.replace(/\s+/g, ' ').trim();
  if (message.author_id === currentUserId) return { text: `You: ${collapsed}`, muted: false };
  return { text: collapsed, muted: false };
}

export interface DmConversationListProps {
  conversations: DirectConversation[];
  status: DmListStatus;
  error: unknown;
  selectedId: string | null;
  currentUserId: string;
  compact?: boolean;
  onSelect: (conversationId: string) => void;
  onRetry: () => void;
  onOpenFriends?: () => void;
}

export function DmConversationList({
  conversations,
  status,
  error,
  selectedId,
  currentUserId,
  compact = false,
  onSelect,
  onRetry,
  onOpenFriends,
}: DmConversationListProps) {
  const subtitle =
    status === 'loading'
      ? 'Loading conversations…'
      : conversations.length === 0
        ? 'No conversations yet'
        : `${conversations.length} ${conversations.length === 1 ? 'conversation' : 'conversations'}`;

  return (
    <nav className={compact ? 'dm-list dm-list--compact' : 'dm-list'} aria-label="Direct messages">
      {compact ? (
        <h1 className="visually-hidden">Messages</h1>
      ) : (
        <header className="dm-list__header">
          <h1 className="dm-list__title">Messages</h1>
          <p className="dm-list__subtitle">{subtitle}</p>
        </header>
      )}

      <div className="dm-list__body">
        {status === 'loading' ? (
          <div className="dm-list__skeleton" role="status" aria-live="polite">
            <span className="visually-hidden">Loading conversations…</span>
            {[0, 1, 2, 3, 4].map((row) => (
              <div key={row} className="dm-conversation-skeleton" aria-hidden="true">
                <span className="skeleton dm-conversation-skeleton__avatar" />
                <div className="dm-conversation-skeleton__lines">
                  <span className="skeleton dm-conversation-skeleton__name" />
                  <span className="skeleton dm-conversation-skeleton__preview" style={{ width: `${74 - (row % 3) * 12}%` }} />
                </div>
              </div>
            ))}
          </div>
        ) : null}

        {status === 'error' ? (
          <div className="dm-list__state">
            <ErrorState
              {...describeDmListFailure(error)}
              onRetry={onRetry}
              headingLevel={2}
              className="error-state--compact"
            />
          </div>
        ) : null}

        {status === 'ready' && conversations.length === 0 ? (
          <div className="dm-list__state dm-list__state--empty">
            <EmptyState
              title="No direct messages yet."
              body="Message a friend to start chatting."
              headingLevel={2}
              primaryAction={onOpenFriends ? { label: 'Message a friend', iconLeft: 'users', onClick: onOpenFriends } : undefined}
            />
          </div>
        ) : null}

        {status === 'ready' && conversations.length > 0 ? (
          <ul className="dm-list__items" aria-label="Conversations">
            {conversations.map((conversation) => {
              const peer = conversation.peer;
              const active = conversation.id === selectedId;
              const unread = conversation.unread_count;
              const activityIso = conversation.last_message_at ?? conversation.last_message?.created_at ?? conversation.created_at;
              const preview = dmPreviewText(conversation, currentUserId);
              const timeLabel = formatConversationTime(activityIso);
              const rowLabel = `${peer.display_name}, @${peer.username}${unread > 0 ? `, ${unread} unread` : ''}`;
              return (
                <li key={conversation.id}>
                  <button
                    type="button"
                    className={active ? 'dm-conversation dm-conversation--active' : 'dm-conversation'}
                    aria-current={active ? 'page' : undefined}
                    aria-label={rowLabel}
                    onClick={() => onSelect(conversation.id)}
                  >
                    <Avatar name={peer.display_name} url={peer.avatar_url} size="md" />
                    <span className="dm-conversation__identity">
                      <span className="dm-conversation__top">
                        <span className="dm-conversation__name" title={peer.display_name}>
                          {peer.display_name}
                        </span>
                        <time
                          className="dm-conversation__time type-mono"
                          dateTime={activityIso}
                          title={formatFullDate(activityIso)}
                        >
                          {timeLabel}
                        </time>
                      </span>
                      <span className="dm-conversation__username type-mono" title={`@${peer.username}`}>
                        @{peer.username}
                      </span>
                      <span className="dm-conversation__bottom">
                        <span
                          className={
                            unread > 0 && !preview.muted
                              ? 'dm-conversation__preview dm-conversation__preview--unread'
                              : 'dm-conversation__preview'
                          }
                        >
                          {preview.text}
                        </span>
                        {unread > 0 ? (
                          <span className="dm-conversation__unread type-mono" aria-hidden="true">
                            {capCount(unread)}
                          </span>
                        ) : null}
                      </span>
                    </span>
                  </button>
                </li>
              );
            })}
          </ul>
        ) : null}
      </div>
    </nav>
  );
}
