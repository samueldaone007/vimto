// Persistent voice surfaces:
// - DesktopVoiceBar: ON AIR strip docked at the bottom of the channel sidebar
//   (does not cover the composer; stays usable while browsing channels/Friends).
// - CompactVoiceBar: fixed 56 px ON AIR mini-bar + expandable bottom sheet with
//   full controls and participant rows (closes without disconnecting).
//
// Connection status changes announce through a polite `role="status"` live
// region; error states use `role="alert"` copy.

import { useCallback, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Alert } from '../../components/Alert';
import { Avatar } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { CordialMeasure } from '../../components/CordialMotifs';
import { Icon } from '../../components/Icon';
import { IconButton } from '../../components/IconButton';
import { rateLimitMessage } from '../auth/error-copy';
import { useVoiceContext } from './VoiceProvider';
import { VoiceControls } from './VoiceControls';
import type { VoiceRosterMember } from './roster';
import type { VoiceController } from './useVoice';

export interface VoiceBarProps {
  onNavigate: (channelId: string, communityId: string) => void;
}

function statusAnnouncement(voice: VoiceController, channelName: string): string {
  switch (voice.status) {
    case 'joining':
      return `Joining ${channelName}…`;
    case 'connected': {
      const suffix = voice.deafened ? ' — deafened' : voice.muted ? ' — you are muted' : '';
      return `Connected to ${channelName}${suffix}`;
    }
    case 'reconnecting':
      return 'Reconnecting voice…';
    case 'error':
      return voice.error?.title ?? 'Voice error';
    default:
      return '';
  }
}

// ---------------------------------------------------------------------------
// Desktop sidebar ON AIR strip
// ---------------------------------------------------------------------------

export function DesktopVoiceBar({ onNavigate }: VoiceBarProps) {
  const voice = useVoiceContext();
  const target = voice.target;
  if (voice.status === 'idle' || !target) return null;

  const roster = voice.getRoster(target.channelId);
  const anySpeaking = roster.some((member) => member.isSpeaking);
  const reconnecting = voice.status === 'reconnecting';
  const isError = voice.status === 'error' && voice.error !== null;
  const announcement = statusAnnouncement(voice, target.channelName);
  const errorMessage =
    voice.error && voice.error.cooldownSecs !== null && voice.cooldownRemaining > 0
      ? rateLimitMessage(voice.cooldownRemaining)
      : voice.error?.message;

  return (
    <section className="voice-bar voice-bar--desktop" aria-label="Voice controls">
      <div className="voice-bar__main">
        <div className="voice-bar__onair-row">
          <span className="voice-onair">
            <span
              className={reconnecting ? 'voice-onair__tally voice-onair__tally--outlined' : 'voice-onair__tally'}
              aria-hidden="true"
            />
            <span className="voice-onair__label type-overline">ON AIR</span>
          </span>
          <CordialMeasure
            level={anySpeaking ? 3 : 0}
            className={
              anySpeaking ? 'voice-measure voice-measure--active voice-bar__meter' : 'voice-measure voice-measure--idle voice-bar__meter'
            }
          />
        </div>
        <button
          type="button"
          className="voice-bar__channel-btn"
          title={`Go to ~${target.channelName}`}
          onClick={() => onNavigate(target.channelId, target.communityId)}
        >
          {target.channelName}
        </button>
        <p className="voice-bar__context type-mono-sm">
          {target.communityName}
          {roster.length > 0 ? ` · ${roster.length} in voice` : ''}
        </p>
        <p
          className={isError ? 'voice-bar__status voice-bar__status--error' : 'voice-bar__status'}
          role={isError ? 'alert' : 'status'}
          aria-live={isError ? 'assertive' : 'polite'}
          aria-atomic="true"
        >
          {isError ? voice.error?.title : announcement}
        </p>
        {isError && errorMessage ? <p className="voice-bar__error-detail">{errorMessage}</p> : null}
      </div>

      {isError && voice.error ? (
        <div className="voice-bar__actions voice-bar__actions--error">
          {voice.error.canRetry && !voice.error.channelGone ? (
            <Button
              type="button"
              variant="secondary"
              size="sm"
              iconLeft="rotate-cw"
              disabled={voice.cooldownRemaining > 0}
              onClick={voice.retry}
            >
              Try again
            </Button>
          ) : null}
          <Button
            type="button"
            variant="danger-outline"
            size="sm"
            iconLeft="phone-off"
            aria-label="Leave voice"
            title="Leave voice"
            onClick={() => voice.leave()}
          >
            Leave
          </Button>
        </div>
      ) : (
        <div className="voice-bar__actions">
          <VoiceControls variant="bar-desktop" />
        </div>
      )}
    </section>
  );
}

// ---------------------------------------------------------------------------
// Compact fixed mini-bar + expandable sheet
// ---------------------------------------------------------------------------

export function CompactVoiceBar({ onNavigate }: VoiceBarProps) {
  const voice = useVoiceContext();
  const [sheetOpen, setSheetOpen] = useState(false);
  const expandRef = useRef<HTMLButtonElement | null>(null);

  useEffect(() => {
    if (voice.status === 'idle' && sheetOpen) {
      setSheetOpen(false);
    }
  }, [voice.status, sheetOpen]);

  const closeSheet = useCallback((): void => {
    setSheetOpen(false);
    window.setTimeout(() => {
      const node = expandRef.current;
      if (node && node.isConnected) node.focus({ preventScroll: true });
    }, 0);
  }, []);

  const target = voice.target;
  if (voice.status === 'idle' || !target) return null;

  const roster = voice.getRoster(target.channelId);
  const anySpeaking = roster.some((member) => member.isSpeaking);
  const reconnecting = voice.status === 'reconnecting';
  const isError = voice.status === 'error' && voice.error !== null;
  const announcement = statusAnnouncement(voice, target.channelName);
  const errorAnnouncement =
    voice.error && voice.error.cooldownSecs !== null && voice.cooldownRemaining > 0
      ? rateLimitMessage(voice.cooldownRemaining)
      : voice.error?.message ?? '';

  const meta = isError
    ? voice.error?.title ?? 'Voice error'
    : reconnecting
      ? `Reconnecting… · ${target.communityName}`
      : voice.status === 'joining'
        ? `Joining… · ${target.communityName}`
        : `${target.communityName} · ${roster.length} in voice`;

  return (
    <>
      <section className="voice-mini" aria-label="Voice controls">
        <span
          className="visually-hidden"
          role={isError ? 'alert' : 'status'}
          aria-live={isError ? 'assertive' : 'polite'}
          aria-atomic="true"
        >
          {isError ? `${voice.error?.title ?? 'Voice error'} ${errorAnnouncement}` : announcement}
        </span>
        <button
          type="button"
          ref={expandRef}
          className="voice-mini__main"
          aria-label={`Voice controls for ~${target.channelName}`}
          aria-haspopup="dialog"
          aria-expanded={sheetOpen}
          onClick={() => setSheetOpen(true)}
        >
          <span className="voice-mini__onair-row">
            <span className="voice-onair">
              <span
                className={reconnecting ? 'voice-onair__tally voice-onair__tally--outlined' : 'voice-onair__tally'}
                aria-hidden="true"
              />
              <span className="voice-onair__label type-overline">ON AIR</span>
            </span>
            <CordialMeasure
              level={anySpeaking ? 3 : 0}
              className={
                anySpeaking ? 'voice-measure voice-measure--active voice-mini__meter' : 'voice-measure voice-measure--idle voice-mini__meter'
              }
            />
          </span>
          <span className="voice-mini__channel">{target.channelName}</span>
          <span className="voice-mini__meta type-mono-sm" title={meta}>
            {meta}
          </span>
        </button>

        {isError && voice.error ? (
          <div className="voice-mini__error-actions">
            {voice.error.canRetry && !voice.error.channelGone ? (
              <IconButton
                label="Try again"
                icon="rotate-cw"
                variant="ghost"
                size="md"
                className="voice-icon-btn"
                disabled={voice.cooldownRemaining > 0}
                onClick={voice.retry}
              />
            ) : null}
            <IconButton
              label="Leave voice"
              icon="phone-off"
              variant="ghost"
              size="md"
              className="voice-icon-btn voice-icon-btn--danger voice-icon-btn--leave"
              onClick={() => voice.leave()}
            />
          </div>
        ) : (
          <VoiceControls variant="bar-compact" />
        )}
      </section>

      {sheetOpen ? <CompactVoiceSheet onClose={closeSheet} onNavigate={onNavigate} /> : null}
    </>
  );
}

function CompactVoiceSheet({ onClose, onNavigate }: { onClose: () => void; onNavigate: VoiceBarProps['onNavigate'] }) {
  const voice = useVoiceContext();
  const sheetRef = useRef<HTMLDivElement | null>(null);
  const closeRef = useRef<HTMLButtonElement | null>(null);
  const target = voice.target;

  useEffect(() => {
    closeRef.current?.focus({ preventScroll: true });
  }, []);

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent): void {
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        onClose();
        return;
      }
      if (event.key !== 'Tab') return;
      const root = sheetRef.current;
      if (!root) return;
      const focusables = Array.from(
        root.querySelectorAll<HTMLElement>('button:not([disabled]), [href], [tabindex]:not([tabindex="-1"])'),
      ).filter((element) => element.offsetParent !== null || element === document.activeElement);
      if (focusables.length === 0) return;
      const first = focusables[0];
      const last = focusables[focusables.length - 1];
      if (!first || !last) return;
      if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first.focus();
      }
    }
    document.addEventListener('keydown', handleKeyDown, true);
    return () => document.removeEventListener('keydown', handleKeyDown, true);
  }, [onClose]);

  if (!target) return null;

  const roster = voice.getRoster(target.channelId);
  const reconnecting = voice.status === 'reconnecting';
  const error = voice.status === 'error' ? voice.error : null;
  const errorMessage =
    error && error.cooldownSecs !== null && voice.cooldownRemaining > 0
      ? rateLimitMessage(voice.cooldownRemaining)
      : error?.message;
  const connectionLine =
    voice.status === 'connected'
      ? `Voice connected · ${roster.length} ${roster.length === 1 ? 'person' : 'people'}`
      : voice.status === 'joining'
        ? 'Joining voice…'
        : reconnecting
          ? 'Reconnecting voice…'
          : error?.title ?? 'Voice unavailable';

  return createPortal(
    <div className="voice-sheet-layer">
      <div className="voice-sheet__scrim" onClick={onClose} aria-hidden="true" />
      <div
        ref={sheetRef}
        className="voice-sheet"
        role="dialog"
        aria-modal="true"
        aria-labelledby="voice-sheet-title"
      >
        <div className="voice-sheet__handle" aria-hidden="true" />
        <header className="voice-sheet__head">
          <div className="voice-sheet__heading">
            <p className="voice-onair type-overline">
              <span
                className={reconnecting ? 'voice-onair__tally voice-onair__tally--outlined' : 'voice-onair__tally'}
                aria-hidden="true"
              />
              <span className="voice-onair__label">ON AIR</span>
            </p>
            <h2 id="voice-sheet-title" className="voice-sheet__title">
              ~{target.channelName}
            </h2>
            <p className="voice-sheet__context type-mono-sm">{target.communityName}</p>
            <p className="voice-sheet__status">{connectionLine}</p>
          </div>
          <IconButton
            buttonRef={closeRef}
            label="Close voice controls"
            icon="x"
            variant="ghost"
            size="md"
            className="voice-sheet__close"
            onClick={onClose}
          />
        </header>

        {error ? (
          <Alert tone={error.tone} icon={error.icon} role="alert" className="voice-sheet__error">
            <div className="voice-error__body">
              <p className="voice-error__title">{error.title}</p>
              <p className="voice-error__message">{errorMessage}</p>
              <div className="voice-error__actions">
                {error.canRetry && !error.channelGone ? (
                  <Button
                    type="button"
                    variant="secondary"
                    size="md"
                    iconLeft="rotate-cw"
                    disabled={voice.cooldownRemaining > 0}
                    onClick={voice.retry}
                  >
                    Try again
                  </Button>
                ) : null}
                <Button
                  type="button"
                  variant="danger-outline"
                  size="md"
                  iconLeft="phone-off"
                  aria-label="Leave voice"
                  onClick={() => voice.leave()}
                >
                  Leave
                </Button>
              </div>
            </div>
          </Alert>
        ) : (
          <>
            {roster.length === 0 ? (
              <p className="voice-sheet__empty">No one&apos;s here yet.</p>
            ) : (
              <ul className="voice-sheet__participants" aria-label={`People in ~${target.channelName}`}>
                {roster.map((member) => (
                  <VoiceSheetRow key={member.identity} member={member} />
                ))}
              </ul>
            )}
            <VoiceControls variant="sheet" />
          </>
        )}

        <button
          type="button"
          className="link-button voice-sheet__view"
          onClick={() => {
            onClose();
            onNavigate(target.channelId, target.communityId);
          }}
        >
          View channel
        </button>
      </div>
    </div>,
    document.body,
  );
}

function VoiceSheetRow({ member }: { member: VoiceRosterMember }) {
  return (
    <li className={member.isSpeaking ? 'voice-sheet-row voice-sheet-row--speaking' : 'voice-sheet-row'}>
      <Avatar name={member.displayName} url={member.avatarUrl} size="md" />
      <div className="voice-sheet-row__identity">
        <span className="voice-sheet-row__name-row">
          <span className="voice-sheet-row__name" title={member.displayName}>
            {member.displayName}
          </span>
          {member.isLocal ? <span className="badge voice-tile__you">You</span> : null}
        </span>
        <span className="voice-sheet-row__meta">
          {member.username ? <span className="type-mono-sm">@{member.username}</span> : null}
          {member.isSpeaking ? <span className="voice-sheet-row__flag">Speaking</span> : null}
          {member.isMuted ? (
            <span className="voice-sheet-row__flag">
              <Icon name="mic-off" size={16} />
              Muted
            </span>
          ) : null}
          {member.isDeafened ? (
            <span className="voice-sheet-row__flag">
              <Icon name="headphone-off" size={16} />
              Deafened
            </span>
          ) : null}
        </span>
      </div>
      <CordialMeasure
        level={member.isSpeaking ? 3 : 0}
        className={
          member.isSpeaking ? 'voice-measure voice-measure--active' : 'voice-measure voice-measure--idle'
        }
      />
    </li>
  );
}
