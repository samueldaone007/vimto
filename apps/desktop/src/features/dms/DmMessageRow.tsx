// DmMessageRow — quiet Modern Cordial DM row (same editorial geometry as
// channel MessageRow). Own messages are labelled "You" with the own-row accent;
// peer messages use their display name. Author-only Edit / Delete menu appears
// on hover/focus (and stays reachable on touch/compact). Edited markers and
// tombstones match channel chat. 404/409 while editing converts the row to a
// tombstone, refetches the latest page and surfaces the mapped notice.

import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent as ReactKeyboardEvent } from 'react';
import { describeDmEditError, type DirectMessage } from '../../lib/dms-api';
import { MESSAGE_MAX_CHARS, charCount, truncateChars } from '../../lib/messages-api';
import { Alert } from '../../components/Alert';
import { Avatar } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { Icon } from '../../components/Icon';
import { Menu, type MenuItemDef } from '../../components/Menu';
import { useMediaQuery } from '../../lib/useMediaQuery';
import { isSessionExpiredError } from '../auth/error-copy';

const timeFormatter = new Intl.DateTimeFormat(undefined, { hour: 'numeric', minute: '2-digit' });
const fullDateFormatter = new Intl.DateTimeFormat(undefined, {
  weekday: 'long',
  year: 'numeric',
  month: 'long',
  day: 'numeric',
  hour: 'numeric',
  minute: '2-digit',
});

function formatTime(iso: string): string {
  const date = new Date(iso);
  return Number.isNaN(date.getTime()) ? '' : timeFormatter.format(date);
}

function formatFullDate(iso: string): string {
  const date = new Date(iso);
  return Number.isNaN(date.getTime()) ? iso : fullDateFormatter.format(date);
}

export interface DmMessageRowProps {
  message: DirectMessage;
  isOwn: boolean;
  grouped: boolean;
  peerName: string;
  onEdit: (messageId: string, content: string) => Promise<void>;
  onRequestDelete: (message: DirectMessage) => void;
  onTombstoned: (messageId: string, notice?: string) => void;
}

export function DmMessageRow({
  message,
  isOwn,
  grouped,
  peerName,
  onEdit,
  onRequestDelete,
  onTombstoned,
}: DmMessageRowProps) {
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState('');
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [limitHit, setLimitHit] = useState(false);
  const textareaRef = useRef<HTMLTextAreaElement | null>(null);
  const finePointer = useMediaQuery('(hover: hover) and (pointer: fine)');

  const isTombstone = message.deleted_at !== null || message.content === null;
  const content = message.content ?? '';
  const time = formatTime(message.created_at);
  const fullDate = formatFullDate(message.created_at);
  const editedFull = message.edited_at ? formatFullDate(message.edited_at) : null;
  const authorLabel = isOwn ? 'You' : message.author.display_name;

  useEffect(() => {
    if (isTombstone && editing) {
      setEditing(false);
      setError(null);
      setSaving(false);
    }
  }, [isTombstone, editing]);

  useLayoutEffect(() => {
    if (!editing) return;
    const el = textareaRef.current;
    if (!el) return;
    el.style.height = 'auto';
    const maxHeight = window.matchMedia('(pointer: coarse)').matches ? 96 : 160;
    el.style.height = `${Math.min(el.scrollHeight, maxHeight)}px`;
    el.style.overflowY = el.scrollHeight > maxHeight ? 'auto' : 'hidden';
  }, [editing, draft]);

  useEffect(() => {
    if (!editing) return;
    const el = textareaRef.current;
    if (!el) return;
    el.focus({ preventScroll: true });
    const end = el.value.length;
    el.setSelectionRange(end, end);
  }, [editing]);

  if (isTombstone) {
    return (
      <li className="message-item message-item--tombstone" role="listitem">
        <article className="message-row message-row--tombstone" aria-label="Message deleted">
          <time className="message-row__time" dateTime={message.created_at} title={fullDate}>
            {time}
          </time>
          <span className="message-row__avatar-space" aria-hidden="true" />
          <div className="message-row__content">
            <div className="message-row__tombstone-line">
              <Icon name="trash-2" size={16} className="message-row__tombstone-icon" />
              <span className="message-row__tombstone-text">This message was deleted.</span>
            </div>
          </div>
        </article>
      </li>
    );
  }

  const menuItems: MenuItemDef[] = isOwn
    ? [
        {
          id: 'edit',
          label: 'Edit message',
          icon: 'pencil',
          onSelect: () => {
            setDraft(content);
            setError(null);
            setLimitHit(false);
            setEditing(true);
          },
        },
        {
          id: 'delete',
          label: 'Delete message',
          icon: 'trash-2',
          tone: 'danger',
          separatorBefore: true,
          onSelect: () => onRequestDelete(message),
        },
      ]
    : [];

  function handleDraftChange(next: string): void {
    const { value, truncated } = truncateChars(next, MESSAGE_MAX_CHARS);
    setDraft(value);
    setLimitHit(truncated || charCount(value) >= MESSAGE_MAX_CHARS);
    if (error) setError(null);
  }

  function cancelEdit(): void {
    if (saving) return;
    setEditing(false);
    setDraft('');
    setError(null);
    setLimitHit(false);
  }

  async function saveEdit(): Promise<void> {
    if (saving) return;
    if (draft.trim().length === 0) {
      setError('Enter a message.');
      textareaRef.current?.focus();
      return;
    }
    setSaving(true);
    setError(null);
    try {
      await onEdit(message.id, draft);
      setEditing(false);
      setDraft('');
      setLimitHit(false);
    } catch (err) {
      if (isSessionExpiredError(err)) return;
      const copy = describeDmEditError(err);
      if (copy.stale) {
        setEditing(false);
        setSaving(false);
        onTombstoned(message.id, copy.message);
        return;
      }
      setError(copy.message);
    } finally {
      setSaving(false);
    }
  }

  function handleEditKeyDown(event: ReactKeyboardEvent<HTMLTextAreaElement>): void {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      cancelEdit();
      return;
    }
    if (event.key === 'Enter' && !event.shiftKey && finePointer && !event.nativeEvent.isComposing) {
      event.preventDefault();
      void saveEdit();
    }
  }

  const articleLabel = isOwn
    ? `Message from you at ${fullDate}`
    : `Message from ${message.author.display_name} at ${fullDate}`;
  const rowClasses = [
    'message-row',
    grouped ? 'message-row--grouped' : 'message-row--ungrouped',
    isOwn ? 'message-row--own' : 'message-row--peer',
    editing ? 'message-row--editing' : '',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <li className="message-item" role="listitem">
      <article className={rowClasses} aria-label={articleLabel}>
        <time className="message-row__time" dateTime={message.created_at} title={fullDate}>
          {time}
        </time>
        {grouped ? (
          <span className="message-row__avatar-space" aria-hidden="true" />
        ) : (
          <span className="message-row__avatar-space">
            <Avatar name={message.author.display_name} url={message.author.avatar_url} size="md" />
          </span>
        )}
        <div className="message-row__content">
          {!grouped ? (
            <div className="message-row__meta">
              <span className="message-row__author">{authorLabel}</span>
              <span className="visually-hidden">{isOwn ? '' : `@${message.author.username} `}</span>
              <time className="message-row__time-inline" dateTime={message.created_at} title={fullDate}>
                {time}
              </time>
            </div>
          ) : (
            <time className="message-row__time-hover" dateTime={message.created_at} title={fullDate}>
              {time}
            </time>
          )}

          {editing ? (
            <div className="message-edit">
              <label className="visually-hidden" htmlFor={`dm-edit-${message.id}`}>
                Edit message to {peerName}
              </label>
              <textarea
                ref={textareaRef}
                id={`dm-edit-${message.id}`}
                className="message-edit__field"
                value={draft}
                rows={1}
                readOnly={saving}
                aria-invalid={error ? true : undefined}
                aria-describedby={
                  error ? `dm-edit-${message.id}-error` : limitHit ? `dm-edit-${message.id}-limit` : undefined
                }
                onChange={(event) => handleDraftChange(event.target.value)}
                onKeyDown={handleEditKeyDown}
              />
              {limitHit ? (
                <p className="message-edit__helper" id={`dm-edit-${message.id}-limit`}>
                  Messages can be up to 4,000 characters.
                </p>
              ) : null}
              {error ? (
                <div id={`dm-edit-${message.id}-error`}>
                  <Alert tone="danger" icon="triangle-alert" role="alert">
                    <p>{error}</p>
                  </Alert>
                </div>
              ) : null}
              <div className="message-edit__actions">
                <Button
                  type="button"
                  variant="primary"
                  size="sm"
                  loading={saving}
                  loadingLabel="Saving…"
                  onClick={() => void saveEdit()}
                >
                  Save changes
                </Button>
                <Button type="button" variant="ghost" size="sm" disabled={saving} onClick={cancelEdit}>
                  Cancel
                </Button>
                {finePointer ? (
                  <span className="message-edit__hint type-mono" aria-hidden="true">
                    Enter to save · Esc to cancel
                  </span>
                ) : null}
              </div>
            </div>
          ) : (
            <div className="message-row__text-line">
              <p className="message-row__body">{content}</p>
              {message.edited_at ? (
                <span className="message-row__edited" title={editedFull ?? undefined}>
                  (edited)
                </span>
              ) : null}
            </div>
          )}

          {message.edited_at && editedFull && !editing ? (
            <span className="visually-hidden">Edited at {editedFull}.</span>
          ) : null}

          {menuItems.length > 0 && !editing ? (
            <div className="message-row__actions">
              <Menu
                label="Message actions for your message"
                align="end"
                items={menuItems}
                trigger={(triggerProps) => {
                  const { ref, ...buttonProps } = triggerProps;
                  return (
                    <button
                      ref={ref}
                      {...buttonProps}
                      type="button"
                      className="icon-btn icon-btn--ghost icon-btn--sm message-row__menu-btn"
                      aria-label="Message actions for your message"
                      title="Message actions"
                    >
                      <Icon name="more-horizontal" size={16} />
                    </button>
                  );
                }}
              />
            </div>
          ) : null}
        </div>
      </article>
    </li>
  );
}
