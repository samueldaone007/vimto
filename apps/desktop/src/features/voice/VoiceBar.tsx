// Persistent voice surfaces:
// - DesktopVoiceBar: On Air card docked in the sidebar bottom (joins an active
//   room, or shows the connected room with mute/deafen/leave controls).
// - CompactVoiceBar: fixed 56 px mini-bar + expandable bottom sheet with full
//   controls and participant rows (closes without disconnecting).
//
// Connection status changes announce through a polite `role="status"` live
// region; error states use `role="alert"` copy.

import { useCallback, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import type { Channel, Community } from '../../lib/communities-api';
import { Alert } from '../../components/Alert';
import { Avatar } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { Icon } from '../../components/Icon';
import { IconButton } from '../../components/IconButton';
import { rateLimitMessage } from '../auth/error-copy';
import { useCalls } from '../calls/CallsProvider';
import { useVoiceContext } from './VoiceProvider';
import { VoiceControls } from './VoiceControls';
import { VoiceScreenStage } from './VoiceScreenStage';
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
      const sharing = voice.localSharingScreen
        ? ' — you are sharing your screen'
        : voice.remoteScreenSharing
          ? ` — ${voice.remoteScreenSharerName ?? 'Someone'} is sharing their screen`
          : '';
      return `Connected to ${channelName}${suffix}${sharing}`;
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
// Desktop sidebar On Air card
// ---------------------------------------------------------------------------

export interface DesktopVoiceBarProps extends VoiceBarProps {
  channels: Channel[];
  community: Community | null;
}

export function DesktopVoiceBar({ onNavigate, channels, community }: DesktopVoiceBarProps) {
  const voice = useVoiceContext();
  const calls = useCalls();
  const target = voice.target;

  let room: { id: string; name: string; communityId: string; communityName: string } | null = null;
  if (target) {
    room = {
      id: target.channelId,
      name: target.channelName,
      communityId: target.communityId,
      communityName: target.communityName,
    };
  } else {
    const active = channels.find((channel) => channel.kind === 'voice' && voice.participantCountFor(channel.id) > 0);
    if (active && community) {
      room = { id: active.id, name: active.name, communityId: community.id, communityName: community.name };
    }
  }
  if (!room) return null;

  const roster = voice.getRoster(room.id);
  if (voice.status === 'idle' && roster.length === 0) return null;

  const isCurrent = target !== null && target.channelId === room.id;
  const reconnecting = isCurrent && voice.status === 'reconnecting';
  const isError = isCurrent && voice.status === 'error' && voice.error !== null;
  const callBusy = calls.blocksVoice;
  const announcement = isCurrent ? statusAnnouncement(voice, room.name) : '';
  const errorMessage =
    voice.error && voice.error.cooldownSecs !== null && voice.cooldownRemaining > 0
      ? rateLimitMessage(voice.cooldownRemaining)
      : voice.error?.message;
  const busyJoin = voice.status === 'joining' || voice.cooldownRemaining > 0 || callBusy;

  function handleJoin(): void {
    if (!room) return;
    void voice.join(
      { id: room.id, name: room.name },
      { id: room.communityId, name: room.communityName },
    );
  }

  return (
    <section
      className={voice.status === 'connected' || reconnecting ? 'onair-card onair-card--active' : 'onair-card'}
      aria-label="Voice room"
      role={isError ? 'alert' : undefined}
    >
      {isCurrent ? (
        <span className="visually-hidden" role="status" aria-live="polite" aria-atomic="true">
          {isError ? `${voice.error?.title ?? 'Voice error'} ${errorMessage ?? ''}` : announcement}
        </span>
      ) : null}

      <div className="onair-card__head">
        <span
          className={reconnecting || isError ? 'voice-dot voice-dot--muted' : 'voice-dot'}
          aria-hidden="true"
        />
        <button
          type="button"
          className="onair-card__name"
          title={`Go to ${room.name}`}
          onClick={() => onNavigate(room.id, room.communityId)}
        >
          {room.name}
        </button>
        <span className="onair-card__count type-mono">{roster.length} in room</span>
      </div>

      {isError && voice.error ? (
        <div className="onair-card__error">
          <p className="onair-card__error-title">{voice.error.title}</p>
          {errorMessage ? <p className="onair-card__error-detail">{errorMessage}</p> : null}
          <div className="onair-card__actions">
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
              variant="primary"
              size="sm"
              iconLeft="phone-off"
              aria-label="Leave voice"
              onClick={() => voice.leave()}
            >
              Leave
            </Button>
          </div>
        </div>
      ) : (
        <>
          <div className="onair-card__row">
            <div className="onair-card__avatars" aria-hidden="true">
              {roster.length === 0 ? (
                <span className="onair-card__empty">Connecting…</span>
              ) : (
                <>
                  {roster.slice(0, 4).map((member) => (
                    <Avatar
                      key={member.identity}
                      name={member.displayName}
                      url={member.avatarUrl}
                      size="sm"
                      className="onair-avatar"
                    />
                  ))}
                  {roster.length > 4 ? <span className="onair-card__more type-mono">+{roster.length - 4}</span> : null}
                </>
              )}
            </div>
            {!isCurrent ? (
              <Button
                type="button"
                variant="primary"
                size="sm"
                disabled={busyJoin}
                title={callBusy ? 'Finish your call first.' : undefined}
                onClick={handleJoin}
              >
                {voice.status === 'joining' ? 'Joining…' : 'Join'}
              </Button>
            ) : null}
          </div>
          {isCurrent && (voice.localSharingScreen || voice.remoteScreenSharing) ? (
            <p className="onair-card__sharing">
              <Icon name="screen-share" size={14} />
              <span>
                {voice.localSharingScreen
                  ? "You're sharing your screen"
                  : `${voice.remoteScreenSharerName ?? 'Someone'} is sharing their screen`}
              </span>
            </p>
          ) : null}
          {isCurrent ? <VoiceControls variant="bar-desktop" /> : null}
        </>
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
        : `${target.communityName} · ${roster.length} in room`;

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
          aria-label={`Voice controls for ${target.channelName}`}
          aria-haspopup="dialog"
          aria-expanded={sheetOpen}
          onClick={() => setSheetOpen(true)}
        >
          <span className="voice-mini__channel-row">
            <span
              className={reconnecting || isError ? 'voice-dot voice-dot--muted' : 'voice-dot'}
              aria-hidden="true"
            />
            <span className="voice-mini__channel">{target.channelName}</span>
          </span>
          <span className="voice-mini__meta type-mono" title={meta}>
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
            <p className="voice-sheet__eyebrow">
              <span className={reconnecting ? 'voice-dot voice-dot--muted' : 'voice-dot'} aria-hidden="true" />
              Voice
            </p>
            <h2 id="voice-sheet-title" className="voice-sheet__title">
              {target.channelName}
            </h2>
            <p className="voice-sheet__context type-mono">{target.communityName}</p>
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
                  variant="primary"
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
            <VoiceScreenStage voice={voice} compact channelName={target.channelName} />
            {roster.length === 0 ? (
              <p className="voice-sheet__empty">No one&apos;s here yet.</p>
            ) : (
              <ul className="voice-sheet__participants" aria-label={`People in ${target.channelName}`}>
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
  const stateLabel = member.isDeafened
    ? 'Deafened'
    : member.isMuted
      ? 'Muted'
      : member.isSpeaking
        ? 'Speaking'
        : 'Listening';
  return (
    <li className={member.isSpeaking ? 'voice-sheet-row voice-sheet-row--speaking' : 'voice-sheet-row'}>
      <div className={member.isSpeaking ? 'voice-sheet-row__avatar voice-sheet-row__avatar--speaking' : 'voice-sheet-row__avatar'}>
        <Avatar name={member.displayName} url={member.avatarUrl} size="md" />
      </div>
      <div className="voice-sheet-row__identity">
        <span className="voice-sheet-row__name-row">
          <span className="voice-sheet-row__name" title={member.displayName}>
            {member.displayName}
          </span>
          {member.isLocal ? <span className="badge voice-tile__you">You</span> : null}
        </span>
        <span className="voice-sheet-row__meta">
          {member.username ? <span className="type-mono">@{member.username}</span> : null}
          <span
            className={
              member.isMuted || member.isDeafened
                ? 'voice-sheet-row__flag voice-sheet-row__flag--muted'
                : member.isSpeaking
                  ? 'voice-sheet-row__flag voice-sheet-row__flag--speaking'
                  : 'voice-sheet-row__flag'
            }
          >
            {member.isMuted || member.isDeafened ? <Icon name="mic-off" size={14} /> : null}
            {stateLabel}
          </span>
          {member.isSharingScreen ? (
            <span className="voice-sheet-row__flag voice-sheet-row__flag--sharing">
              <Icon name="screen-share" size={14} />
              Sharing screen
            </span>
          ) : null}
        </span>
      </div>
    </li>
  );
}
