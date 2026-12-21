// Phase 7 — app-modal Cordial Press CallOverlay.
//
// Full-viewport dark stage (fixed dark tokens in both themes) rendered via a
// portal above the shell at --z-call-overlay. One layout per call phase:
//   incoming / outgoing  → centered stage card (avatar, name, Call/Timer/etc.)
//   connecting           → centered card + End call
//   active / reconnecting→ voice card or full-bleed video stage with PiP,
//                          remote camera-off placeholder, controls cluster
//   error                → centered card + inline error alert + Try again / End
//   ended                → centered card + disposition copy + Close
//
// Accessibility: focus trap, initial focus on the heading container, shell
// inert, Escape = Decline (incoming) / Cancel (outgoing) / Close (ended /
// non-retryable error), ignored for active/reconnecting. Only outgoing and
// ended/error-with-Close dismiss via Escape; incoming Escape declines per the
// frozen Phase 7 contract. Timers are not live-announced each second.

import { useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { Alert } from '../../components/Alert';
import { Avatar } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { CordialMeasure } from '../../components/CordialMotifs';
import { Icon } from '../../components/Icon';
import type { CallPhase } from './CallsProvider';
import { useCalls, type CallsController } from './CallsProvider';

function formatCallDuration(totalSeconds: number): string {
  const seconds = Math.max(0, Math.floor(totalSeconds));
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = seconds % 60;
  if (h > 0) return `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

function liveAnnouncement(calls: CallsController): string {
  const name = calls.peer?.displayName ?? 'Unknown caller';
  switch (calls.phase) {
    case 'incoming':
      return `Incoming ${calls.video ? 'video' : 'voice'} call from ${name}`;
    case 'outgoing':
      return calls.outgoingRinging ? `Ringing ${name}` : `Calling ${name}`;
    case 'connecting':
      return `Connecting to ${name}…`;
    case 'active': {
      const extras: string[] = [];
      if (calls.muted) extras.push('you are muted');
      if (calls.cameraNotice) extras.push('camera unavailable, audio only');
      return `Connected to ${name}${extras.length > 0 ? ` — ${extras.join(', ')}` : ''}`;
    }
    case 'reconnecting':
      return 'Reconnecting call…';
    case 'error':
      return calls.error ? `${calls.error.title} ${calls.error.message}` : 'Call error';
    case 'ended':
      return calls.disposition?.message ?? 'Call ended';
    default:
      return '';
  }
}

export function CallOverlay() {
  const calls = useCalls();
  if (calls.phase === 'idle') return null;
  return <CallOverlaySurface calls={calls} />;
}

function CallOverlaySurface({ calls }: { calls: CallsController }) {
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const headingRef = useRef<HTMLHeadingElement | null>(null);
  const remoteVideoContainerRef = useRef<HTMLDivElement | null>(null);
  const localVideoContainerRef = useRef<HTMLDivElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);
  const callsRef = useRef(calls);
  callsRef.current = calls;

  const titleId = 'call-overlay-title';
  const descId = 'call-overlay-desc';
  const phase = calls.phase;

  // Mount: capture invoker focus, make the shell inert, and restore on close.
  useEffect(() => {
    const active = document.activeElement;
    const stored = callsRef.current.invokerFocus;
    previousFocusRef.current =
      stored && stored.isConnected
        ? stored
        : active instanceof HTMLElement && active !== document.body
          ? active
          : null;
    const root = document.getElementById('root');
    root?.setAttribute('inert', '');
    return () => {
      root?.removeAttribute('inert');
      const previous = previousFocusRef.current;
      window.setTimeout(() => {
        if (previous && previous.isConnected) {
          previous.focus({ preventScroll: true });
        } else {
          const fallback = document.querySelector<HTMLElement>('#ws-main, .compact-main');
          fallback?.focus({ preventScroll: true });
        }
      }, 0);
    };
  }, []);

  // Initial focus per phase: heading container for ringing; first control /
  // heading for connecting/active/error/ended.
  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;
    const active = document.activeElement;
    const ringing = phase === 'incoming' || phase === 'outgoing';
    if (ringing || !active || active === document.body || !dialog.contains(active)) {
      headingRef.current?.focus({ preventScroll: true });
    }
  }, [phase]);

  // Keyboard: focus trap + Escape semantics (contract).
  useEffect(() => {
    function onKeyDown(event: KeyboardEvent): void {
      const current = callsRef.current;
      if (event.key === 'Escape') {
        if (current.phase === 'incoming') {
          event.preventDefault();
          event.stopPropagation();
          void current.decline();
        } else if (current.phase === 'outgoing') {
          event.preventDefault();
          event.stopPropagation();
          void current.cancel();
        } else if (current.phase === 'ended') {
          event.preventDefault();
          event.stopPropagation();
          current.closeEnded();
        } else if (current.phase === 'error' && !current.error?.retryable) {
          event.preventDefault();
          event.stopPropagation();
          current.dismissError();
        }
        // connecting / active / reconnecting / retryable error: Escape ignored.
        return;
      }
      if (event.key !== 'Tab') return;
      const dialog = dialogRef.current;
      if (!dialog) return;
      const focusables = Array.from(
        dialog.querySelectorAll<HTMLElement>(
          'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
        ),
      ).filter((element) => element.offsetParent !== null);
      if (focusables.length === 0) {
        event.preventDefault();
        headingRef.current?.focus({ preventScroll: true });
        return;
      }
      const first = focusables[0];
      const last = focusables[focusables.length - 1];
      if (!first || !last) return;
      const active = document.activeElement;
      const inside = active instanceof Node && dialog.contains(active);
      if (event.shiftKey) {
        if (!inside || active === first || active === headingRef.current) {
          event.preventDefault();
          last.focus();
        }
      } else if (!inside || active === last) {
        event.preventDefault();
        first.focus();
      }
    }
    document.addEventListener('keydown', onKeyDown, true);
    return () => document.removeEventListener('keydown', onKeyDown, true);
  }, []);

  // Remote video: attach the subscribed video track into the full-bleed stage.
  // The element is muted because remote audio plays through the single hidden
  // audio element managed by CallsProvider (exactly one audio path).
  useEffect(() => {
    const track = calls.remoteVideoTrack;
    const container = remoteVideoContainerRef.current;
    if (!track || !container) return;
    const element = track.attach();
    element.setAttribute('data-vimto-call-remote-video', '');
    element.className = 'call-remote-video__el';
    element.autoplay = true;
    element.setAttribute('playsinline', 'true');
    element.muted = true;
    element.style.width = '100%';
    element.style.height = '100%';
    element.style.objectFit = 'cover';
    container.replaceChildren(element);
    void (element as HTMLMediaElement).play?.().catch(() => undefined);
    return () => {
      try {
        track.detach(element);
      } catch {
        /* ignore */
      }
      element.remove();
    };
  }, [calls.remoteVideoTrack]);

  // Local self-view: muted mirrored preview; camera-off placeholder lives in JSX.
  useEffect(() => {
    const track = calls.localVideoTrack;
    const container = localVideoContainerRef.current;
    if (!track || !container) return;
    const element = track.attach();
    element.setAttribute('data-vimto-call-self-video', '');
    element.className = 'call-selfview__el';
    element.autoplay = true;
    element.setAttribute('playsinline', 'true');
    element.muted = true;
    element.style.width = '100%';
    element.style.height = '100%';
    element.style.objectFit = 'cover';
    element.style.transform = 'scaleX(-1)';
    container.replaceChildren(element);
    void (element as HTMLMediaElement).play?.().catch(() => undefined);
    return () => {
      try {
        track.detach(element);
      } catch {
        /* ignore */
      }
      element.remove();
    };
  }, [calls.localVideoTrack]);

  const peerName = calls.peer?.displayName ?? 'Unknown caller';
  const peerUsername = calls.peer?.username ?? null;
  const peerAvatar = calls.peer?.avatarUrl ?? null;

  return createPortal(
    <div
      ref={dialogRef}
      className={[
        'call-overlay',
        `call-overlay--${phase}`,
        calls.video ? 'call-overlay--video' : 'call-overlay--voice',
      ].join(' ')}
      role={phase === 'incoming' ? 'alertdialog' : 'dialog'}
      aria-modal="true"
      aria-labelledby={titleId}
      aria-describedby={descId}
      data-call-phase={phase}
    >
      <p
        className="visually-hidden"
        role={phase === 'error' ? 'alert' : 'status'}
        aria-live={phase === 'error' ? 'assertive' : 'polite'}
        aria-atomic="true"
      >
        {liveAnnouncement(calls)}
      </p>

      {phase === 'incoming' || phase === 'outgoing' ? (
        <div className="call-stage">
          <section className="call-card call-card--ringing">
            <header className="call-card__overline-row">
              <p className="call-onair type-overline">
                <span className="call-onair__tally" aria-hidden="true" />
                <span>{phase === 'incoming' ? 'INCOMING CALL' : calls.outgoingRinging ? 'RINGING' : 'CALLING'}</span>
              </p>
              <Icon
                name={calls.video ? 'video' : 'phone'}
                size={18}
                className="call-card__kind-icon"
              />
            </header>
            <div
              className={
                phase === 'incoming'
                  ? 'call-card__avatar-wrap call-card__avatar-wrap--breathing'
                  : 'call-card__avatar-wrap'
              }
            >
              <Avatar name={peerName} url={peerAvatar} size="lg" />
            </div>
            <h2 id={titleId} ref={headingRef} tabIndex={-1} className="call-card__name">
              {peerName}
            </h2>
            {peerUsername ? <p className="call-card__username type-mono-sm">@{peerUsername}</p> : null}
            <p id={descId} className="call-card__label">
              {phase === 'incoming'
                ? `Incoming ${calls.video ? 'video' : 'voice'} call`
                : `Calling ${peerName}…`}
            </p>
            {phase === 'incoming' ? (
              <p className="call-card__helper">Calls ring only while Vimto is open. 30s timeout.</p>
            ) : calls.outgoingRinging ? (
              <p className="call-card__helper call-card__ringing">
                <Icon name="loader-circle" size={16} className="spinner" />
                Ringing…
              </p>
            ) : (
              <p className="call-card__helper">
                {calls.video ? 'Video call' : 'Voice call'}
              </p>
            )}

            {calls.actionError ? (
              <Alert tone="danger" icon="triangle-alert" role="alert" className="call-alert">
                <p className="call-alert__message">{calls.actionError}</p>
              </Alert>
            ) : null}

            <div className="call-card__actions">
              {phase === 'incoming' ? (
                <>
                  <Button
                    type="button"
                    variant="danger-outline"
                    size="lg"
                    iconLeft="phone-off"
                    disabled={calls.actionPending}
                    onClick={() => void calls.decline()}
                  >
                    Decline
                  </Button>
                  <Button
                    type="button"
                    variant="primary"
                    size="lg"
                    iconLeft={calls.video ? 'video' : 'phone'}
                    loading={calls.actionPending}
                    loadingLabel="Accepting…"
                    onClick={() => void calls.accept()}
                  >
                    Accept
                  </Button>
                </>
              ) : (
                <Button
                  type="button"
                  variant="secondary"
                  size="lg"
                  iconLeft="phone-off"
                  onClick={() => void calls.cancel()}
                >
                  Cancel
                </Button>
              )}
            </div>
          </section>
        </div>
      ) : null}

      {phase === 'connecting' ? (
        <div className="call-stage">
          <section className="call-card call-card--connecting">
            <p className="call-onair type-overline">
              <span className="call-onair__tally call-onair__tally--outlined" aria-hidden="true" />
              <span>CONNECTING CALL</span>
            </p>
            <div className="call-card__avatar-wrap">
              <Avatar name={peerName} url={peerAvatar} size="lg" />
            </div>
            <h2 id={titleId} ref={headingRef} tabIndex={-1} className="call-card__name">
              {peerName}
            </h2>
            {peerUsername ? <p className="call-card__username type-mono-sm">@{peerUsername}</p> : null}
            <p id={descId} className="call-card__label">
              <Icon name="loader-circle" size={16} className="spinner call-card__spinner" />
              Connecting…
            </p>
            <div className="call-card__actions">
              <Button
                type="button"
                variant="danger-outline"
                size="lg"
                iconLeft="phone-off"
                aria-label="End call"
                onClick={calls.endCall}
              >
                End call
              </Button>
            </div>
          </section>
        </div>
      ) : null}

      {(phase === 'active' || phase === 'reconnecting') && !calls.video ? (
        <div className="call-stage">
          <section className="call-card call-card--voice-active">
            <p className="call-onair type-overline">
              <span
                className={
                  phase === 'reconnecting'
                    ? 'call-onair__tally call-onair__tally--outlined'
                    : 'call-onair__tally'
                }
                aria-hidden="true"
              />
              <span>ON AIR</span>
            </p>
            <div
              className={
                calls.remoteSpeaking
                  ? 'call-card__avatar-wrap call-card__avatar-wrap--speaking'
                  : 'call-card__avatar-wrap'
              }
            >
              <Avatar name={peerName} url={peerAvatar} size="lg" />
            </div>
            <h2 id={titleId} ref={headingRef} tabIndex={-1} className="call-card__name">
              {peerName}
            </h2>
            {peerUsername ? <p className="call-card__username type-mono-sm">@{peerUsername}</p> : null}
            <div className="call-card__callmate">
              <p id={descId} className="call-card__status">
                {phase === 'reconnecting' ? 'Reconnecting call…' : 'Connected'}
              </p>
              <p className="call-card__timer type-mono-sm" aria-hidden="true">
                {formatCallDuration(calls.durationSeconds)}
              </p>
            </div>
            <div className="call-card__signals">
              <CordialMeasure
                level={calls.remoteSpeaking ? 3 : 0}
                className={
                  calls.remoteSpeaking
                    ? 'voice-measure voice-measure--active call-card__measure'
                    : 'voice-measure voice-measure--idle call-card__measure'
                }
              />
              {calls.remoteSpeaking ? <span className="call-card__signal-text">Speaking</span> : null}
              {calls.remoteMuted ? (
                <span className="call-card__signal-text">
                  <Icon name="mic-off" size={16} />
                  Muted
                </span>
              ) : null}
            </div>
            {calls.muted ? (
              <p className="call-card__flag">
                <Icon name="mic-off" size={16} />
                You are muted
              </p>
            ) : null}
            {phase === 'reconnecting' ? (
              <p className="call-card__flag call-card__flag--warning">
                <Icon name="loader-circle" size={16} className="spinner" />
                Reconnecting call…
              </p>
            ) : null}
            <CallControls video={false} phase={phase} />
          </section>
        </div>
      ) : null}

      {(phase === 'active' || phase === 'reconnecting') && calls.video ? (
        <div className="call-video-stage">
          <div ref={remoteVideoContainerRef} className="call-remote-video" aria-hidden="true" />
          {!calls.remoteVideoTrack ? (
            <div className="call-remote-off" aria-hidden="true">
              <Avatar name={peerName} url={peerAvatar} size="lg" />
              <p className="call-remote-off__text">{peerName}&apos;s camera is off</p>
            </div>
          ) : null}
          <header className="call-video-header">
            <div className="call-video-header__row">
              <div className="call-video-header__identity">
                <p className="call-onair type-overline">
                  <span
                    className={
                      phase === 'reconnecting'
                        ? 'call-onair__tally call-onair__tally--outlined'
                        : 'call-onair__tally'
                    }
                    aria-hidden="true"
                  />
                  <span>ON AIR</span>
                </p>
                <h2 id={titleId} ref={headingRef} tabIndex={-1} className="call-video__name">
                  {peerName}
                </h2>
                <p id={descId} className="call-video__status">
                  {phase === 'reconnecting' ? 'Reconnecting call…' : 'Connected'}
                  <span aria-hidden="true"> · </span>
                  <span className="call-timer type-mono-sm" aria-hidden="true">
                    {formatCallDuration(calls.durationSeconds)}
                  </span>
                </p>
                <div className="call-video__signals">
                  <CordialMeasure
                    level={calls.remoteSpeaking ? 3 : 0}
                    className={
                      calls.remoteSpeaking
                        ? 'voice-measure voice-measure--active call-video__measure'
                        : 'voice-measure voice-measure--idle call-video__measure'
                    }
                  />
                  {calls.remoteSpeaking ? <span className="call-video__flag">Speaking</span> : null}
                  {calls.remoteMuted ? (
                    <span className="call-video__flag">
                      <Icon name="mic-off" size={16} />
                      Muted
                    </span>
                  ) : null}
                  {calls.muted ? (
                    <span className="call-video__flag">
                      <Icon name="mic-off" size={16} />
                      You are muted
                    </span>
                  ) : null}
                  {calls.cameraNotice ? (
                    <span className="call-video__flag">
                      <Icon name="video-off" size={16} />
                      {calls.cameraNotice}
                    </span>
                  ) : null}
                </div>
              </div>
              <div className="call-video__selfview" aria-hidden="true">
                <div
                  ref={localVideoContainerRef}
                  className={
                    calls.localVideoTrack && calls.cameraOn
                      ? 'call-selfview__video'
                      : 'call-selfview__video call-selfview__video--off'
                  }
                />
                {!(calls.localVideoTrack && calls.cameraOn) ? (
                  <span className="call-selfview__label">Camera off</span>
                ) : null}
              </div>
            </div>
          </header>
          <footer className="call-video-footer">
            <CallControls video phase={phase} />
          </footer>
        </div>
      ) : null}

      {phase === 'error' && calls.error ? (
        <div className="call-stage">
          <section className="call-card call-card--error">
            <p className="call-onair type-overline">
              <span className="call-onair__tally call-onair__tally--outlined" aria-hidden="true" />
              <span>CALL ERROR</span>
            </p>
            <div className="call-card__avatar-wrap">
              <Avatar name={peerName} url={peerAvatar} size="lg" />
            </div>
            <h2 id={titleId} ref={headingRef} tabIndex={-1} className="call-card__name">
              {peerName}
            </h2>
            {peerUsername ? <p className="call-card__username type-mono-sm">@{peerUsername}</p> : null}
            <p id={descId} className="call-card__label">
              {calls.error.title}
            </p>
            <Alert tone="danger" icon={calls.error.icon} role="alert" className="call-alert">
              <p className="call-alert__message">{calls.error.message}</p>
            </Alert>
            <div className="call-card__actions">
              {calls.error.retryable ? (
                <>
                  <Button
                    type="button"
                    variant="secondary"
                    size="lg"
                    iconLeft="rotate-cw"
                    onClick={calls.retryMedia}
                  >
                    Try again
                  </Button>
                  <Button
                    type="button"
                    variant="danger-outline"
                    size="lg"
                    iconLeft="phone-off"
                    aria-label="End call"
                    onClick={calls.endCall}
                  >
                    End call
                  </Button>
                </>
              ) : (
                <Button
                  type="button"
                  variant="secondary"
                  size="lg"
                  iconLeft="x"
                  onClick={calls.dismissError}
                >
                  Close
                </Button>
              )}
            </div>
          </section>
        </div>
      ) : null}

      {phase === 'ended' ? (
        <div className="call-stage">
          <section className="call-card call-card--ended">
            <p className="call-onair type-overline">
              <span className="call-onair__tally call-onair__tally--outlined" aria-hidden="true" />
              <span>CALL ENDED</span>
            </p>
            <div className="call-card__avatar-wrap">
              <Avatar name={peerName} url={peerAvatar} size="lg" />
            </div>
            <h2 id={titleId} ref={headingRef} tabIndex={-1} className="call-card__name">
              {peerName}
            </h2>
            <p id={descId} className="call-card__label">
              {calls.disposition?.message ?? 'Call ended.'}
            </p>
            <div className="call-card__actions">
              <Button
                type="button"
                variant="secondary"
                size="lg"
                iconLeft="x"
                onClick={calls.closeEnded}
              >
                Close
              </Button>
            </div>
          </section>
        </div>
      ) : null}
    </div>,
    document.body,
  );
}

function CallControls({ video, phase }: { video: boolean; phase: CallPhase }) {
  const calls = useCalls();
  const reconnecting = phase === 'reconnecting';
  const muteLabel = calls.muted ? 'Unmute microphone' : 'Mute microphone';
  const cameraLabel = calls.cameraOn ? 'Turn camera off' : 'Turn camera on';
  const cameraDisabled = reconnecting || !calls.cameraAvailable;
  const cameraTitle = reconnecting
    ? 'Reconnecting call…'
    : !calls.cameraAvailable
      ? 'Camera unavailable — audio only.'
      : cameraLabel;

  return (
    <div className="call-controls" role="group" aria-label="Call controls">
      <div className="call-control-wrap">
        <button
          type="button"
          className={
            calls.muted
              ? 'call-control call-control--mute call-control--pressed'
              : 'call-control call-control--mute'
          }
          aria-label={muteLabel}
          aria-pressed={calls.muted}
          title={reconnecting ? 'Reconnecting call…' : muteLabel}
          disabled={reconnecting}
          onClick={calls.toggleMute}
        >
          <Icon name={calls.muted ? 'mic-off' : 'mic'} size={22} />
        </button>
        <span className="call-control__label" aria-hidden="true">
          {calls.muted ? 'Unmute' : 'Mute'}
        </span>
      </div>

      {video ? (
        <div className="call-control-wrap">
          <button
            type="button"
            className={
              calls.cameraOn
                ? 'call-control call-control--camera call-control--pressed'
                : 'call-control call-control--camera'
            }
            aria-label={cameraLabel}
            aria-pressed={calls.cameraOn}
            title={cameraTitle}
            disabled={cameraDisabled}
            onClick={calls.toggleCamera}
          >
            <Icon name={calls.cameraOn ? 'video' : 'video-off'} size={22} />
          </button>
          <span className="call-control__label" aria-hidden="true">
            {calls.cameraOn ? 'Camera' : 'Camera off'}
          </span>
        </div>
      ) : null}

      <div className="call-control-wrap">
        <button
          type="button"
          className="call-control call-control--end"
          aria-label="End call"
          title="End call"
          onClick={calls.endCall}
        >
          <Icon name="phone-off" size={24} />
        </button>
        <span className="call-control__label" aria-hidden="true">
          End call
        </span>
      </div>
    </div>
  );
}
