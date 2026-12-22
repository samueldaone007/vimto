// Phase 7 — app-modal Modern Cordial CallOverlay.
//
// Full-viewport fixed-dark stage (same dark palette in both themes) rendered via a
// portal above the shell at --z-call-overlay. One layout per call phase:
//   incoming / outgoing   → centered stage card (112 px avatar, name, kind/status)
//   connecting            → centered card + End Call
//   active / reconnecting → voice stage or full-bleed video stage with PiP,
//                           remote camera-off placeholder, controls pill
//   error                 → centered card + inline error alert + Try again / End
//   ended                 → centered card + disposition copy + Close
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
import { Icon } from '../../components/Icon';
import { ScreenShareVideo } from '../../components/ScreenShareVideo';
import type { CallPhase } from './CallsProvider';
import { useCalls, type CallsController } from './CallsProvider';
import { CallAudioDevicesControl } from './CallAudioDevicesControl';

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
      if (calls.localScreenSharing) extras.push('you are sharing your screen');
      else if (calls.remoteScreenSharing) extras.push(`${name} is sharing their screen`);
      return `Connected to ${name}${extras.length > 0 ? ` — ${extras.join(', ')}` : ''}`;
    }
    case 'reconnecting': {
      if (calls.localScreenSharing) return 'Reconnecting call… You are sharing your screen';
      if (calls.remoteScreenSharing) return `Reconnecting call… ${name} is sharing their screen`;
      return 'Reconnecting call…';
    }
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
  // Video stage (remote camera + self-view) is unmounted while a screen-share
  // stage replaces it; include visibility in the attach-effect deps so tracks
  // re-attach into the freshly mounted containers when the video stage returns.
  const videoStageVisible =
    (phase === 'active' || phase === 'reconnecting') &&
    calls.video &&
    !calls.localScreenSharing &&
    !calls.remoteScreenSharing;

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

  // Screen-share stage swaps replace the footer/controls DOM; if the focused
  // control was unmounted, land focus on the new stage heading instead of body.
  const screenStage = calls.localScreenSharing ? 'local' : calls.remoteScreenSharing ? 'remote' : 'none';
  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;
    const active = document.activeElement;
    if (!active || active === document.body || !dialog.contains(active)) {
      headingRef.current?.focus({ preventScroll: true });
    }
  }, [screenStage]);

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
    element.style.objectFit = 'contain';
    element.style.objectPosition = 'center';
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
  }, [calls.remoteVideoTrack, videoStageVisible]);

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
    element.style.objectFit = 'contain';
    element.style.objectPosition = 'center';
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
  }, [calls.localVideoTrack, videoStageVisible]);

  const peerName = calls.peer?.displayName ?? 'Unknown caller';
  const peerUsername = calls.peer?.username ?? null;
  const peerAvatar = calls.peer?.avatarUrl ?? null;
  const timer = formatCallDuration(calls.durationSeconds);
  const livePhase = phase === 'active' || phase === 'reconnecting';
  const localScreenStage = livePhase && calls.localScreenSharing;
  const remoteScreenStage = livePhase && !calls.localScreenSharing && calls.remoteScreenSharing;
  const remoteSharerName = calls.remoteScreenSharerName ?? peerName;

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
            <div className="call-stage__top">
              <span className="call-pill">
                <Icon name={calls.video ? 'video' : 'phone'} size={16} />
                {calls.video ? 'Video call' : 'Voice call'}
              </span>
              <span className="call-stage__meta type-mono">
                {phase === 'incoming' ? 'Incoming' : calls.outgoingRinging ? 'Ringing…' : 'Calling…'}
              </span>
            </div>
            <div className={phase === 'incoming' ? 'call-avatar call-avatar--ringing' : 'call-avatar'}>
              <Avatar name={peerName} url={peerAvatar} size="lg" />
            </div>
            <h2 id={titleId} ref={headingRef} tabIndex={-1} className="call-card__name">
              {peerName}
            </h2>
            {peerUsername ? <p className="call-stage__handle type-mono">@{peerUsername}</p> : null}
            <p id={descId} className="call-stage__status">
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
              <p className="call-card__helper">{calls.video ? 'Video call' : 'Voice call'}</p>
            )}

            {calls.actionError ? (
              <Alert tone="danger" icon="triangle-alert" role="alert" className="call-alert">
                <p className="call-alert__message">{calls.actionError}</p>
              </Alert>
            ) : null}

            <div className="call-stage__actions">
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
            <div className="call-stage__top">
              <span className="call-pill">
                <Icon name={calls.video ? 'video' : 'phone'} size={16} />
                {calls.video ? 'Video call' : 'Voice call'}
              </span>
              <span className="call-stage__meta type-mono">Connecting…</span>
            </div>
            <div className="call-avatar">
              <Avatar name={peerName} url={peerAvatar} size="lg" />
            </div>
            <h2 id={titleId} ref={headingRef} tabIndex={-1} className="call-card__name">
              {peerName}
            </h2>
            {peerUsername ? <p className="call-stage__handle type-mono">@{peerUsername}</p> : null}
            <p id={descId} className="call-stage__status">
              <Icon name="loader-circle" size={16} className="spinner call-card__spinner" />
              Connecting…
            </p>
            <div className="call-stage__actions">
              <Button
                type="button"
                variant="primary"
                size="lg"
                iconLeft="phone-off"
                aria-label="End Call"
                onClick={calls.endCall}
              >
                End Call
              </Button>
            </div>
          </section>
        </div>
      ) : null}

      {livePhase && !localScreenStage && !remoteScreenStage && !calls.video ? (
        <div className="call-stage call-stage--voice">
          <header className="call-stage__header">
            <div className="call-stage__who">
              <h2 id={titleId} ref={headingRef} tabIndex={-1} className="call-stage__name">
                {peerName}
              </h2>
              <p id={descId} className="call-stage__meta type-mono">
                <span>1:1 Call</span>
                <span aria-hidden="true"> · </span>
                <span className="call-timer">{timer}</span>
              </p>
            </div>
            <span className="call-pill">
              <Icon name="phone" size={14} />
              Voice call
            </span>
          </header>

          <div className="call-stage__center">
            <div className={calls.remoteSpeaking ? 'call-avatar call-avatar--speaking' : 'call-avatar'}>
              <Avatar name={peerName} url={peerAvatar} size="lg" />
            </div>
            <p className="call-stage__status">
              {phase === 'reconnecting'
                ? 'Reconnecting call…'
                : calls.remoteSpeaking
                  ? 'Speaking'
                  : calls.remoteMuted
                    ? 'Muted'
                    : 'Connected'}
            </p>
            {peerUsername ? <p className="call-stage__handle type-mono">@{peerUsername}</p> : null}
            <div className="call-stage__flags">
              {calls.remoteSpeaking ? <span className="call-flag">Speaking</span> : null}
              {calls.remoteMuted ? (
                <span className="call-flag">
                  <Icon name="mic-off" size={14} />
                  Muted
                </span>
              ) : null}
              {calls.muted ? (
                <span className="call-flag">
                  <Icon name="mic-off" size={14} />
                  You are muted
                </span>
              ) : null}
              {phase === 'reconnecting' ? (
                <span className="call-flag call-flag--warning">
                  <Icon name="loader-circle" size={14} className="spinner" />
                  Reconnecting call…
                </span>
              ) : null}
            </div>
          </div>

          <footer className="call-stage__footer">
            <CallControls video={false} phase={phase} />
          </footer>
        </div>
      ) : null}

      {localScreenStage ? (
        <div className="call-stage call-stage--screen-local">
          <header className="call-stage__header">
            <div className="call-stage__who">
              <h2 id={titleId} ref={headingRef} tabIndex={-1} className="call-stage__name">
                {peerName}
              </h2>
              <p className="call-stage__meta type-mono">
                <span>1:1 Call</span>
                <span aria-hidden="true"> · </span>
                <span className="call-timer">{timer}</span>
              </p>
            </div>
            <span className="call-pill">
              <Icon name="screen-share" size={14} />
              Screen sharing
            </span>
          </header>

          <div className="call-stage__center">
            <div className="call-screen-local" role="group" aria-label="Screen sharing">
              <span className="call-screen-local__badge" aria-hidden="true">
                <Icon name="screen-share" size={28} />
              </span>
              <h3 className="call-screen-local__title">You&apos;re sharing your screen</h3>
              <p id={descId} className="call-screen-local__status">
                {phase === 'reconnecting'
                  ? 'Reconnecting call… Your screen share will resume automatically.'
                  : 'Everyone in this call can see your screen.'}
              </p>
              <div className="call-screen-local__actions">
                <Button
                  type="button"
                  variant="secondary"
                  size="md"
                  iconLeft="screen-share-off"
                  onClick={calls.stopScreenShare}
                >
                  Stop sharing
                </Button>
              </div>
            </div>
            {calls.muted ? (
              <div className="call-stage__flags">
                <span className="call-flag">
                  <Icon name="mic-off" size={14} />
                  You are muted
                </span>
                {phase === 'reconnecting' ? (
                  <span className="call-flag call-flag--warning">
                    <Icon name="loader-circle" size={14} className="spinner" />
                    Reconnecting call…
                  </span>
                ) : null}
              </div>
            ) : phase === 'reconnecting' ? (
              <div className="call-stage__flags">
                <span className="call-flag call-flag--warning">
                  <Icon name="loader-circle" size={14} className="spinner" />
                  Reconnecting call…
                </span>
              </div>
            ) : null}
          </div>

          <footer className="call-stage__footer">
            <CallControls video={calls.video} phase={phase} />
          </footer>
        </div>
      ) : null}

      {remoteScreenStage ? (
        <div className="call-screen-stage">
          <header className="call-screen-stage__bar">
            <div className="call-stage__who">
              <h2 id={titleId} ref={headingRef} tabIndex={-1} className="call-video__name">
                {peerName}
              </h2>
              <p id={descId} className="call-screen-stage__sharing">
                <Icon name="screen-share" size={14} />
                <span>{remoteSharerName} is sharing their screen</span>
              </p>
              <p className="call-video__status type-mono">
                <span>{phase === 'reconnecting' ? 'Reconnecting call…' : '1:1 Call'}</span>
                <span aria-hidden="true"> · </span>
                <span className="call-timer">{timer}</span>
              </p>
            </div>
            <div className="call-video__signals">
              <span className="call-pill">
                <Icon name="screen-share" size={14} />
                Screen share
              </span>
              {calls.remoteMuted ? (
                <span className="call-flag">
                  <Icon name="mic-off" size={14} />
                  Muted
                </span>
              ) : null}
              {calls.muted ? (
                <span className="call-flag">
                  <Icon name="mic-off" size={14} />
                  You are muted
                </span>
              ) : null}
              {phase === 'reconnecting' ? (
                <span className="call-flag call-flag--warning">
                  <Icon name="loader-circle" size={14} className="spinner" />
                  Reconnecting
                </span>
              ) : null}
            </div>
          </header>

          <div className="call-screen-stage__video">
            <ScreenShareVideo
              track={calls.remoteScreenTrack}
              label={`${remoteSharerName}'s shared screen`}
              className="call-screen-stage__screen"
            />
            {!calls.remoteScreenTrack ? (
              <div className="call-screen-stage__pending" role="status" aria-live="polite">
                <Icon name="loader-circle" size={20} className="spinner" />
                <span>Connecting shared screen…</span>
              </div>
            ) : null}
          </div>

          <footer className="call-video-footer">
            <CallControls video={calls.video} phase={phase} />
          </footer>
        </div>
      ) : null}

      {livePhase && !localScreenStage && !remoteScreenStage && calls.video ? (
        <div className="call-video-stage">
          <div ref={remoteVideoContainerRef} className="call-remote-video" aria-hidden="true" />
          {!calls.remoteVideoTrack ? (
            <div className="call-remote-off" aria-hidden="true">
              <div className={calls.remoteSpeaking ? 'call-avatar call-avatar--speaking' : 'call-avatar'}>
                <Avatar name={peerName} url={peerAvatar} size="lg" />
              </div>
              <p className="call-remote-off__text">{peerName}&apos;s camera is off</p>
              {calls.remoteSpeaking ? <p className="call-remote-off__sub">Speaking</p> : null}
            </div>
          ) : null}
          <header className="call-video-header">
            <div className="call-stage__who">
              <h2 id={titleId} ref={headingRef} tabIndex={-1} className="call-video__name">
                {peerName}
              </h2>
              <p id={descId} className="call-video__status type-mono">
                <span>{phase === 'reconnecting' ? 'Reconnecting call…' : '1:1 Call'}</span>
                <span aria-hidden="true"> · </span>
                <span className="call-timer">{timer}</span>
              </p>
            </div>
            <div className="call-video__signals">
              <span className="call-pill">
                <Icon name="video" size={14} />
                Video call
              </span>
              {calls.remoteSpeaking ? <span className="call-flag">Speaking</span> : null}
              {calls.remoteMuted ? (
                <span className="call-flag">
                  <Icon name="mic-off" size={14} />
                  Muted
                </span>
              ) : null}
              {calls.muted ? (
                <span className="call-flag">
                  <Icon name="mic-off" size={14} />
                  You are muted
                </span>
              ) : null}
              {calls.cameraNotice ? (
                <span className="call-flag">
                  <Icon name="video-off" size={14} />
                  {calls.cameraNotice}
                </span>
              ) : null}
              {phase === 'reconnecting' ? (
                <span className="call-flag call-flag--warning">
                  <Icon name="loader-circle" size={14} className="spinner" />
                  Reconnecting
                </span>
              ) : null}
            </div>
          </header>

          <div className="call-video__selfview" aria-label="Your video preview">
            <div
              ref={localVideoContainerRef}
              className={
                calls.localVideoTrack && calls.cameraOn
                  ? 'call-selfview__video'
                  : 'call-selfview__video call-selfview__video--off'
              }
            />
            {!(calls.localVideoTrack && calls.cameraOn) ? (
              <>
                <span className="call-selfview__avatar" aria-hidden="true">
                  <Avatar name="You" size="sm" />
                </span>
                <span className="call-selfview__label">You</span>
              </>
            ) : null}
          </div>

          <footer className="call-video-footer">
            <CallControls video phase={phase} />
          </footer>
        </div>
      ) : null}

      {phase === 'error' && calls.error ? (
        <div className="call-stage">
          <section className="call-card call-card--error">
            <div className="call-stage__top">
              <span className="call-pill">
                <Icon name="triangle-alert" size={16} />
                Call error
              </span>
            </div>
            <div className="call-avatar">
              <Avatar name={peerName} url={peerAvatar} size="lg" />
            </div>
            <h2 id={titleId} ref={headingRef} tabIndex={-1} className="call-card__name">
              {peerName}
            </h2>
            {peerUsername ? <p className="call-stage__handle type-mono">@{peerUsername}</p> : null}
            <p id={descId} className="call-stage__status">
              {calls.error.title}
            </p>
            <Alert tone="danger" icon={calls.error.icon} role="alert" className="call-alert">
              <p className="call-alert__message">{calls.error.message}</p>
            </Alert>
            <div className="call-stage__actions">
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
                    variant="primary"
                    size="lg"
                    iconLeft="phone-off"
                    aria-label="End Call"
                    onClick={calls.endCall}
                  >
                    End Call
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
            <div className="call-stage__top">
              <span className="call-pill">
                <Icon name="phone-off" size={16} />
                Call ended
              </span>
            </div>
            <div className="call-avatar">
              <Avatar name={peerName} url={peerAvatar} size="lg" />
            </div>
            <h2 id={titleId} ref={headingRef} tabIndex={-1} className="call-card__name">
              {peerName}
            </h2>
            <p id={descId} className="call-stage__status">
              {calls.disposition?.message ?? 'Call ended.'}
            </p>
            <div className="call-stage__actions">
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
  const peerName = calls.peer?.displayName ?? 'The other person';
  const screenLabel = calls.localScreenSharing ? 'Stop sharing' : 'Share screen';
  const screenDisabled = calls.localScreenSharing
    ? false
    : reconnecting || calls.remoteScreenSharing || calls.screenShareStarting;
  const screenTitle = calls.localScreenSharing
    ? 'Stop sharing'
    : calls.remoteScreenSharing
      ? `${peerName} is sharing their screen.`
      : reconnecting
        ? 'Reconnecting call…'
        : calls.screenShareStarting
          ? 'Choose a screen to share…'
          : 'Share screen';

  return (
    <div className="call-controls" role="group" aria-label="Call controls">
      <CallAudioDevicesControl />
      <button
        type="button"
        className={calls.muted ? 'call-control call-control--pressed' : 'call-control'}
        aria-label={muteLabel}
        aria-pressed={calls.muted}
        title={reconnecting ? 'Reconnecting call…' : muteLabel}
        disabled={reconnecting}
        onClick={calls.toggleMute}
      >
        <Icon name={calls.muted ? 'mic-off' : 'mic'} size={20} />
      </button>

      {video ? (
        <button
          type="button"
          className={calls.cameraOn ? 'call-control call-control--pressed' : 'call-control'}
          aria-label={cameraLabel}
          aria-pressed={calls.cameraOn}
          title={cameraTitle}
          disabled={cameraDisabled}
          onClick={calls.toggleCamera}
        >
          <Icon name={calls.cameraOn ? 'video' : 'video-off'} size={20} />
        </button>
      ) : null}

      {calls.screenShareSupported ? (
        <button
          type="button"
          className={calls.localScreenSharing ? 'call-control call-control--pressed' : 'call-control'}
          aria-label={screenLabel}
          aria-pressed={calls.localScreenSharing}
          aria-busy={calls.screenShareStarting || undefined}
          title={screenTitle}
          disabled={screenDisabled}
          onClick={calls.localScreenSharing ? calls.stopScreenShare : calls.startScreenShare}
        >
          <Icon name={calls.localScreenSharing ? 'screen-share-off' : 'screen-share'} size={20} />
        </button>
      ) : null}

      <button
        type="button"
        className="call-control call-control--end"
        aria-label="End Call"
        title="End Call"
        onClick={calls.endCall}
      >
        <Icon name="phone-off" size={18} />
        <span>End Call</span>
      </button>
    </div>
  );
}
