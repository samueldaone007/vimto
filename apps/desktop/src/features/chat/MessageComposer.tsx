// MessageComposer — Cordial Press index-card slip (COMPONENTS.md §2.4 / §4.3):
// TO: #channel overline + Drop on focus, auto-growing plain-text textarea,
// 4,000 Unicode-character limit with counter from 90% and paste trimming,
// Enter sends on fine pointers (Shift+Enter newline; IME-safe) while the Send
// stamp is always present for touch/keyboard. Draft is owned by the parent so
// failures keep it and per-channel drafts survive switching.

import { useId, useLayoutEffect, useRef, useState, type FormEvent, type KeyboardEvent as ReactKeyboardEvent } from 'react';
import { Button } from '../../components/Button';
import { CordialDrop } from '../../components/CordialMotifs';
import { MESSAGE_MAX_CHARS, charCount, truncateChars } from '../../lib/messages-api';
import { useMediaQuery } from '../../lib/useMediaQuery';

const COUNTER_THRESHOLD = Math.floor(MESSAGE_MAX_CHARS * 0.9);
const numberFormatter = new Intl.NumberFormat('en-US');

export interface MessageComposerProps {
  channelName: string;
  value: string;
  onChange: (value: string) => void;
  onSend: () => void;
  onTyping: () => void;
  sending: boolean;
  /** Read-only when offline or reconnecting; draft is preserved. */
  disabledReason: 'offline' | 'reconnecting' | null;
  cooldownActive: boolean;
}

export function MessageComposer({
  channelName,
  value,
  onChange,
  onSend,
  onTyping,
  sending,
  disabledReason,
  cooldownActive,
}: MessageComposerProps) {
  const generatedId = useId();
  const fieldId = `${generatedId}-message`;
  const helpId = `${generatedId}-help`;
  const helperId = `${generatedId}-status`;
  const counterId = `${generatedId}-counter`;
  const limitId = `${generatedId}-limit`;
  const textareaRef = useRef<HTMLTextAreaElement | null>(null);
  const [limitNotice, setLimitNotice] = useState(false);
  const finePointer = useMediaQuery('(hover: hover) and (pointer: fine)');

  const count = charCount(value);
  const showCounter = count >= COUNTER_THRESHOLD;
  const readOnly = disabledReason !== null;
  const canSend =
    value.trim().length > 0 && !sending && disabledReason === null && !cooldownActive;

  // Auto-grow up to the composer max height, then scroll internally.
  useLayoutEffect(() => {
    const el = textareaRef.current;
    if (!el) return;
    el.style.height = 'auto';
    const maxHeight = window.matchMedia('(pointer: coarse)').matches ? 112 : 160;
    el.style.height = `${Math.min(el.scrollHeight, maxHeight)}px`;
    el.style.overflowY = el.scrollHeight > maxHeight ? 'auto' : 'hidden';
  }, [value, channelName]);

  const describedByIds: string[] = [];
  if (finePointer) describedByIds.push(helpId);
  if (disabledReason === 'offline' || disabledReason === 'reconnecting') describedByIds.push(helperId);
  if (showCounter) describedByIds.push(counterId);
  if (limitNotice) describedByIds.push(limitId);
  const describedBy = describedByIds.length > 0 ? describedByIds.join(' ') : undefined;

  function handleChange(next: string): void {
    const { value: truncatedValue, truncated } = truncateChars(next, MESSAGE_MAX_CHARS);
    setLimitNotice(truncated);
    onChange(truncatedValue);
    if (truncatedValue.trim().length > 0) onTyping();
  }

  function submit(): void {
    if (!canSend) return;
    onSend();
  }

  function handleSubmit(event: FormEvent<HTMLFormElement>): void {
    event.preventDefault();
    submit();
  }

  function handleKeyDown(event: ReactKeyboardEvent<HTMLTextAreaElement>): void {
    if (event.key !== 'Enter' || event.shiftKey || event.nativeEvent.isComposing) return;
    if (!finePointer) return;
    event.preventDefault();
    submit();
  }

  return (
    <div className="composer-shell">
      {disabledReason === 'offline' ? (
        <p className="composer-helper" id={helperId}>
          You&apos;re offline. Reconnect to send messages.
        </p>
      ) : null}
      {disabledReason === 'reconnecting' ? (
        <p className="composer-helper" id={helperId}>
          Reconnecting… You can send again once you&apos;re connected.
        </p>
      ) : null}

      <form className="composer" aria-label={`Message #${channelName}`} onSubmit={handleSubmit} aria-busy={sending || undefined}>
        <div className="composer__topline">
          <span className="composer__to" aria-hidden="true">
            <CordialDrop className="composer__drop" size={16} />
            <span>TO: #{channelName}</span>
          </span>
          <span className="composer__meta">
            {showCounter ? (
              <span className="composer__counter type-mono-sm" id={counterId}>
                {numberFormatter.format(count)} / {numberFormatter.format(MESSAGE_MAX_CHARS)}
              </span>
            ) : finePointer ? (
              <span className="composer__hint type-mono-sm" aria-hidden="true">
                ENTER = SEND
              </span>
            ) : null}
          </span>
        </div>

        <label className="visually-hidden" htmlFor={fieldId}>
          Message #{channelName}
        </label>
        <textarea
          ref={textareaRef}
          id={fieldId}
          name="message"
          className="composer__field"
          value={value}
          rows={1}
          placeholder={`Message #${channelName}`}
          readOnly={readOnly}
          aria-disabled={readOnly || undefined}
          aria-describedby={describedBy}
          onChange={(event) => handleChange(event.target.value)}
          onKeyDown={handleKeyDown}
        />

        {limitNotice ? (
          <p className="composer__limit" id={limitId}>
            Messages can be up to 4,000 characters.
          </p>
        ) : null}

        <div className="composer__footer">
          <span className="composer__shortcut visually-hidden" id={helpId}>
            Press Enter to send, Shift+Enter for a new line
          </span>
          <Button
            type="submit"
            variant="primary"
            size="md"
            iconLeft="send-horizontal"
            loading={sending}
            loadingLabel="Sending…"
            disabled={!canSend}
            className="composer__send"
            aria-label="Send message"
          >
            Send
          </Button>
        </div>
      </form>
    </div>
  );
}
