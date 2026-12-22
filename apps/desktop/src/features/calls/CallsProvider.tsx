// Phase 7 — 1:1 call state manager + LiveKit media.
//
// One call at a time, mounted inside VoiceProvider so calls and voice channels
// are mutually exclusive: starting or accepting a call cleanly leaves any
// active voice channel first. State machine:
//   idle → incoming | outgoing → connecting → active ⇄ reconnecting
//   → idle on ended/declined/cancelled/timeout; error for media failures.
//
// Call signalling is REST + best-effort WS events (`call.ring`, `call.accepted`,
// `call.declined`, `call.ended`). Media is a single LiveKit Room per call:
// token → Room.connect → mic (+ camera for video). Explicit consent: the
// microphone/camera are never requested until Start call / Accept (or retry).
// Call media failures roll back to a clean state; mic denial keeps the accepted
// call for Try again / End call; camera denial degrades to audio only.
//
// No call media token or stream is logged or persisted.

import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import { ConnectionState, Room, RoomEvent, Track } from 'livekit-client';
import { buildAudioRoomOptions, registerActiveAudioRoom } from '../../lib/audioDevices';
import {
  getLocalScreenShare,
  isScreenShareAudio,
  isScreenShareCancelError,
  isScreenShareSupported,
  listRemoteScreenShares,
  localWinsScreenShareRace,
  SCREEN_SHARE_CAPTURE_OPTIONS,
  stopLocalScreenShareBestEffort,
} from '../../lib/screenShare';
import { playSound, setCallActive, startCallTone } from '../../lib/sounds';
import type { PublicUser } from '../../lib/auth-api';
import { parseUserEnvelope } from '../../lib/auth-api';
import { ApiError } from '../../lib/api';
import { authedRequest } from '../auth/session';
import {
  acceptCall as apiAcceptCall,
  cancelCall as apiCancelCall,
  declineCall as apiDeclineCall,
  endCall as apiEndCall,
  startCall as apiStartCall,
  type Call,
  type CallMedia,
} from '../../lib/calls-api';
import type { RealtimeClientEvent } from '../../lib/realtime';
import type { ToastTone } from '../../components/Toast';
import {
  describeCallActionError,
  describeCallConnectError,
  describeCallMicError,
  describeStartCallError,
  isSessionExpiredError,
  type CallMediaFailure,
} from '../auth/error-copy';
import { useRealtime } from '../realtime/RealtimeProvider';
import { useVoiceContext } from '../voice/VoiceProvider';
import { CallOverlay } from './CallOverlay';

export type CallPhase =
  | 'idle'
  | 'incoming'
  | 'outgoing'
  | 'connecting'
  | 'active'
  | 'reconnecting'
  | 'ended'
  | 'error';

export type CallDirection = 'incoming' | 'outgoing';

export interface CallPeer {
  id: string;
  displayName: string;
  username: string | null;
  avatarUrl: string | null;
  /** True when only the short id fallback was available. */
  isFallback: boolean;
}

export interface CallDisposition {
  kind: 'connection-lost' | 'ended';
  message: string;
}

export interface CallsController {
  phase: CallPhase;
  call: Call | null;
  direction: CallDirection | null;
  peer: CallPeer | null;
  video: boolean;
  muted: boolean;
  cameraOn: boolean;
  cameraAvailable: boolean;
  cameraNotice: string | null;
  durationSeconds: number;
  error: CallMediaFailure | null;
  disposition: CallDisposition | null;
  actionError: string | null;
  outgoingRinging: boolean;
  actionPending: boolean;
  starting: boolean;
  /** True while a call is ringing/connecting/active/reconnecting or starting. */
  inProgress: boolean;
  /** Voice Join/Switch actions should be disabled (ringing or active call). */
  blocksVoice: boolean;
  cooldownRemaining: number;
  remoteSpeaking: boolean;
  remoteMuted: boolean;
  remoteVideoTrack: Track | null;
  localVideoTrack: Track | null;
  /** True when the browser exposes getDisplayMedia (start control hidden otherwise). */
  screenShareSupported: boolean;
  /** Local participant is publishing a screen share. */
  localScreenSharing: boolean;
  /** The 1:1 peer is publishing a screen share (even before the track subscribes). */
  remoteScreenSharing: boolean;
  localScreenTrack: Track | null;
  remoteScreenTrack: Track | null;
  /** Peer display name while remote screen sharing is active. */
  remoteScreenSharerName: string | null;
  /** A start request / browser screen picker is in flight. */
  screenShareStarting: boolean;
  /** Explicit user-gesture screen share start (video-only capture). */
  startScreenShare: () => void;
  /** Stop the local screen share (unpublish + stop capture). */
  stopScreenShare: () => void;
  /** Element focused before the outgoing call opened (for focus return). */
  invokerFocus: HTMLElement | null;
  startCall: (peer: PublicUser, video: boolean) => Promise<void>;
  accept: () => Promise<void>;
  decline: () => Promise<void>;
  cancel: () => Promise<void>;
  endCall: () => void;
  dismissError: () => void;
  closeEnded: () => void;
  retryMedia: () => void;
  toggleMute: () => void;
  toggleCamera: () => void;
}

const CallContext = createContext<CallsController | null>(null);

// Memory-only peer cache ("per session"): names/avatars for call overlays.
const peerCache = new Map<string, CallPeer>();

function peerFromUser(user: PublicUser): CallPeer {
  return {
    id: user.id,
    displayName: user.display_name,
    username: user.username,
    avatarUrl: user.avatar_url,
    isFallback: false,
  };
}

function fallbackPeer(id: string): CallPeer {
  const short = id.replace(/-/g, '').slice(0, 8) || 'member';
  return {
    id,
    displayName: `Member ${short}`,
    username: null,
    avatarUrl: null,
    isFallback: true,
  };
}

async function fetchCallPeer(id: string): Promise<CallPeer | null> {
  const cached = peerCache.get(id);
  if (cached) return cached;
  try {
    const payload = await authedRequest<unknown>(`/v1/users/${encodeURIComponent(id)}`);
    const user = parseUserEnvelope(payload);
    const resolved = peerFromUser(user);
    peerCache.set(id, resolved);
    return resolved;
  } catch {
    return null;
  }
}

interface CallAudioEntry {
  track: Track;
  element: HTMLMediaElement;
  identity: string;
}

const CALL_AUDIO_ATTR = 'data-vimto-call-audio';

export interface CallsProviderProps {
  user: PublicUser;
  pushToast: (tone: ToastTone, message: string) => void;
  children: ReactNode;
}

export function CallsProvider({ user, pushToast, children }: CallsProviderProps) {
  const { subscribe } = useRealtime();
  const voice = useVoiceContext();

  const [phase, setPhase] = useState<CallPhase>('idle');
  const phaseRef = useRef<CallPhase>('idle');
  const [call, setCall] = useState<Call | null>(null);
  const callRef = useRef<Call | null>(null);
  const [direction, setDirection] = useState<CallDirection | null>(null);
  const directionRef = useRef<CallDirection | null>(null);
  const [peer, setPeer] = useState<CallPeer | null>(null);
  const peerRef = useRef<CallPeer | null>(null);
  const [video, setVideo] = useState(false);
  const videoRef = useRef(false);
  const [muted, setMutedState] = useState(false);
  const mutedRef = useRef(false);
  const [cameraOn, setCameraOnState] = useState(false);
  const cameraOnRef = useRef(false);
  const [cameraAvailable, setCameraAvailable] = useState(true);
  const cameraAvailableRef = useRef(true);
  const [cameraNotice, setCameraNotice] = useState<string | null>(null);
  const [durationSeconds, setDurationSeconds] = useState(0);
  const [error, setError] = useState<CallMediaFailure | null>(null);
  const errorRef = useRef<CallMediaFailure | null>(null);
  const [disposition, setDisposition] = useState<CallDisposition | null>(null);
  const [actionError, setActionError] = useState<string | null>(null);
  const [outgoingRinging, setOutgoingRinging] = useState(false);
  const [actionPending, setActionPending] = useState(false);
  const actionPendingRef = useRef(false);
  const [starting, setStarting] = useState(false);
  const startingRef = useRef(false);
  const [cooldownUntil, setCooldownUntil] = useState<number | null>(null);
  const cooldownUntilRef = useRef<number | null>(null);
  const [clockNow, setClockNow] = useState<number>(() => Date.now());
  const [remoteSpeaking, setRemoteSpeaking] = useState(false);
  const [remoteMuted, setRemoteMuted] = useState(false);
  const [remoteVideoTrack, setRemoteVideoTrack] = useState<Track | null>(null);
  const [localVideoTrack, setLocalVideoTrack] = useState<Track | null>(null);
  const [localScreenSharing, setLocalScreenSharing] = useState(false);
  const localScreenSharingRef = useRef(false);
  const [remoteScreenSharing, setRemoteScreenSharing] = useState(false);
  const remoteScreenSharingRef = useRef(false);
  const [localScreenTrack, setLocalScreenTrack] = useState<Track | null>(null);
  const [remoteScreenTrack, setRemoteScreenTrack] = useState<Track | null>(null);
  const [screenShareStarting, setScreenShareStarting] = useState(false);
  const screenShareStartingRef = useRef(false);
  const screenShareOpRef = useRef(0);
  const raceRevokeRef = useRef(false);

  const roomRef = useRef<Room | null>(null);
  const unregisterAudioRoomRef = useRef<(() => void) | null>(null);
  const mediaRef = useRef<CallMedia | null>(null);
  const audioEntriesRef = useRef<Map<string, CallAudioEntry>>(new Map());
  const connectedAtRef = useRef<number | null>(null);
  const opSeqRef = useRef(0);
  const connectingCallIdRef = useRef<string | null>(null);
  const closedCallIdsRef = useRef<Set<string>>(new Set());
  /** Call seeded from a push-notification URL (?call=&from=&video=) until it ends. */
  const seededCallIdRef = useRef<string | null>(null);
  const seededTimeoutRef = useRef<number | null>(null);
  /** Call id that already played call.connected (retries/reconnects do not replay). */
  const connectedSoundCallRef = useRef<string | null>(null);
  /** Last call id that played an ended/missed tone (prevents duplicate end sounds). */
  const endedSoundCallRef = useRef<string | null>(null);
  const reconnectTimerRef = useRef<number | null>(null);
  const invokerFocusRef = useRef<HTMLElement | null>(null);
  const mountedRef = useRef(true);
  const pushToastRef = useRef(pushToast);
  pushToastRef.current = pushToast;
  const voiceRef = useRef(voice);
  voiceRef.current = voice;
  const userRef = useRef(user);
  userRef.current = user;

  // ---- primitive commit helpers ----

  const commitPhase = useCallback((next: CallPhase): void => {
    phaseRef.current = next;
    if (mountedRef.current) setPhase(next);
  }, []);

  const commitCall = useCallback((next: Call | null): void => {
    callRef.current = next;
    if (mountedRef.current) setCall(next);
  }, []);

  const commitDirection = useCallback((next: CallDirection | null): void => {
    directionRef.current = next;
    if (mountedRef.current) setDirection(next);
  }, []);

  const commitPeer = useCallback((next: CallPeer | null): void => {
    peerRef.current = next;
    if (mountedRef.current) setPeer(next);
  }, []);

  const commitMuted = useCallback((next: boolean): void => {
    mutedRef.current = next;
    if (mountedRef.current) setMutedState(next);
  }, []);

  const commitCameraOn = useCallback((next: boolean): void => {
    cameraOnRef.current = next;
    if (mountedRef.current) setCameraOnState(next);
  }, []);

  const commitCameraAvailable = useCallback((next: boolean): void => {
    cameraAvailableRef.current = next;
    if (mountedRef.current) setCameraAvailable(next);
  }, []);

  const commitError = useCallback((next: CallMediaFailure | null): void => {
    errorRef.current = next;
    if (mountedRef.current) setError(next);
  }, []);

  const rememberClosedCall = useCallback((callId: string): void => {
    const set = closedCallIdsRef.current;
    set.add(callId);
    if (set.size > 200) {
      const first = set.values().next().value;
      if (first) set.delete(first);
    }
  }, []);

  /** Play one call.ended/missed tone per call id (never double for one transition). */
  const playCallEndSound = useCallback((kind: 'ended' | 'missed', callId?: string | null): void => {
    try {
      if (callId) {
        if (endedSoundCallRef.current === callId) return;
        endedSoundCallRef.current = callId;
      }
      playSound(kind === 'missed' ? 'call.missed' : 'call.ended');
    } catch {
      /* audio is best-effort */
    }
  }, []);

  const clearReconnectTimer = useCallback((): void => {
    if (reconnectTimerRef.current !== null) {
      window.clearTimeout(reconnectTimerRef.current);
      reconnectTimerRef.current = null;
    }
  }, []);

  // ---- remote audio (hidden elements; remote video handled by CallOverlay) ----

  const detachAudioEntry = useCallback((entry: CallAudioEntry): void => {
    try {
      entry.track.detach(entry.element);
    } catch {
      /* ignore */
    }
    try {
      entry.element.pause();
    } catch {
      /* ignore */
    }
    entry.element.remove();
  }, []);

  const clearCallAudio = useCallback((): void => {
    for (const entry of audioEntriesRef.current.values()) detachAudioEntry(entry);
    audioEntriesRef.current.clear();
  }, [detachAudioEntry]);

  const attachRemoteAudio = useCallback(
    (room: Room, track: Track, trackSid: string, identity: string): void => {
      if (roomRef.current !== room) return;
      if (track.kind !== Track.Kind.Audio) return;
      if (isScreenShareAudio(undefined, track)) return;
      const key = trackSid || `${identity}:audio`;
      if (audioEntriesRef.current.has(key)) return;
      const element = track.attach();
      element.autoplay = true;
      element.setAttribute('playsinline', 'true');
      element.setAttribute(CALL_AUDIO_ATTR, identity);
      element.style.display = 'none';
      document.body.appendChild(element);
      audioEntriesRef.current.set(key, { track, element, identity });
      void element.play?.().catch(() => undefined);
    },
    [],
  );

  const detachRemoteAudio = useCallback(
    (track: Track, trackSid?: string): void => {
      for (const [key, entry] of Array.from(audioEntriesRef.current.entries())) {
        if (entry.track === track || (trackSid && key === trackSid)) {
          detachAudioEntry(entry);
          audioEntriesRef.current.delete(key);
        }
      }
    },
    [detachAudioEntry],
  );

  const detachAudioForIdentity = useCallback(
    (identity: string): void => {
      for (const [key, entry] of Array.from(audioEntriesRef.current.entries())) {
        if (entry.identity === identity) {
          detachAudioEntry(entry);
          audioEntriesRef.current.delete(key);
        }
      }
    },
    [detachAudioEntry],
  );

  const detachRoomAudioControl = useCallback((): void => {
    unregisterAudioRoomRef.current?.();
    unregisterAudioRoomRef.current = null;
  }, []);

  const disposeRoom = useCallback((room: Room, disconnect: boolean): void => {
    stopLocalScreenShareBestEffort(room);
    try {
      room.removeAllListeners();
    } catch {
      /* ignore */
    }
    if (disconnect) {
      try {
        void Promise.resolve(room.disconnect(true)).catch(() => undefined);
      } catch {
        /* ignore */
      }
    }
  }, []);

  const clearMediaState = useCallback((): void => {
    connectedAtRef.current = null;
    localScreenSharingRef.current = false;
    remoteScreenSharingRef.current = false;
    screenShareStartingRef.current = false;
    raceRevokeRef.current = false;
    screenShareOpRef.current += 1;
    commitMuted(false);
    commitCameraOn(false);
    commitCameraAvailable(true);
    if (mountedRef.current) {
      setCameraNotice(null);
      setRemoteSpeaking(false);
      setRemoteMuted(false);
      setRemoteVideoTrack(null);
      setLocalVideoTrack(null);
      setLocalScreenSharing(false);
      setRemoteScreenSharing(false);
      setLocalScreenTrack(null);
      setRemoteScreenTrack(null);
      setScreenShareStarting(false);
      setDurationSeconds(0);
    }
  }, [commitCameraAvailable, commitCameraOn, commitMuted]);

  const teardownRoom = useCallback((): void => {
    const room = roomRef.current;
    roomRef.current = null;
    detachRoomAudioControl();
    clearReconnectTimer();
    clearCallAudio();
    if (room) disposeRoom(room, true);
    clearMediaState();
  }, [clearCallAudio, clearMediaState, clearReconnectTimer, detachRoomAudioControl, disposeRoom]);

  const resetToIdle = useCallback(
    (options: { closeCallId?: string } = {}): void => {
      if (options.closeCallId) rememberClosedCall(options.closeCallId);
      if (seededTimeoutRef.current !== null) {
        window.clearTimeout(seededTimeoutRef.current);
        seededTimeoutRef.current = null;
      }
      seededCallIdRef.current = null;
      opSeqRef.current += 1;
      connectingCallIdRef.current = null;
      invokerFocusRef.current = null;
      teardownRoom();
      mediaRef.current = null;
      commitPhase('idle');
      commitCall(null);
      commitDirection(null);
      commitPeer(null);
      videoRef.current = false;
      if (mountedRef.current) {
        setVideo(false);
        setError(null);
        setDisposition(null);
        setActionError(null);
        setActionPending(false);
        setOutgoingRinging(false);
      }
      errorRef.current = null;
      actionPendingRef.current = false;
    },
    [clearReconnectTimer, commitCall, commitDirection, commitPeer, commitPhase, rememberClosedCall, teardownRoom],
  );

  // ---- media state helpers ----

  // Camera tracks only — screen-share publications are tracked separately so
  // they never masquerade as the camera feed / "camera off" placeholder.
  const readRemoteVideoTrack = (room: Room): Track | null => {
    for (const remote of room.remoteParticipants.values()) {
      for (const publication of remote.videoTrackPublications.values()) {
        if (publication.source !== Track.Source.Camera) continue;
        const track = publication.track;
        if (track && track.kind === Track.Kind.Video && !track.isMuted) return track;
      }
    }
    return null;
  };

  const readLocalVideoTrack = (room: Room): Track | null => {
    for (const publication of room.localParticipant.videoTrackPublications.values()) {
      if (publication.source !== Track.Source.Camera) continue;
      const track = publication.track;
      if (track && track.kind === Track.Kind.Video && !track.isMuted) return track;
    }
    return null;
  };

  const revokeRaceRef = useRef<(room: Room) => void>(() => undefined);

  const refreshMediaState = useCallback((room: Room, skipRaceCheck = false): void => {
    if (roomRef.current !== room || !mountedRef.current) return;
    const remoteVideo = readRemoteVideoTrack(room);
    setRemoteVideoTrack((previous) => (previous === remoteVideo ? previous : remoteVideo));
    const localVideo = readLocalVideoTrack(room);
    setLocalVideoTrack((previous) => (previous === localVideo ? previous : localVideo));

    // Screen share: local publication + deterministic smallest-identity remote.
    const localShare = getLocalScreenShare(room);
    const localSharingNow = localShare !== null;
    localScreenSharingRef.current = localSharingNow;
    const remoteShares = listRemoteScreenShares(room.remoteParticipants.values());
    const remoteWinner = remoteShares[0] ?? null;
    const remoteSharingNow = remoteWinner !== null;
    remoteScreenSharingRef.current = remoteSharingNow;
    const localShareTrack = localShare?.track ?? null;
    const remoteShareTrack = remoteWinner?.track ?? null;
    setLocalScreenSharing((previous) => (previous === localSharingNow ? previous : localSharingNow));
    setLocalScreenTrack((previous) => (previous === localShareTrack ? previous : localShareTrack));
    setRemoteScreenSharing((previous) => (previous === remoteSharingNow ? previous : remoteSharingNow));
    setRemoteScreenTrack((previous) => (previous === remoteShareTrack ? previous : remoteShareTrack));

    const remote = room.remoteParticipants.values().next().value;
    const nextRemoteMuted = remote ? !remote.isMicrophoneEnabled : false;
    setRemoteMuted((previous) => (previous === nextRemoteMuted ? previous : nextRemoteMuted));
    if (videoRef.current && cameraAvailableRef.current && phaseRef.current === 'active') {
      const liveCam = room.localParticipant.isCameraEnabled;
      if (liveCam !== cameraOnRef.current) {
        cameraOnRef.current = liveCam;
        setCameraOnState(liveCam);
      }
    }

    // Single-sharer race: smaller identity wins. A local sharer that loses
    // stops its capture and gets one calm toast; the winner keeps sharing.
    if (
      !skipRaceCheck &&
      localSharingNow &&
      remoteWinner &&
      !localWinsScreenShareRace(room.localParticipant.identity, remoteWinner.identity)
    ) {
      revokeRaceRef.current(room);
    }
  }, []);

  const revokeLocalScreenShareForRace = useCallback(
    (room: Room): void => {
      if (raceRevokeRef.current) return;
      raceRevokeRef.current = true;
      void (async () => {
        try {
          await room.localParticipant.setScreenShareEnabled(false);
        } catch {
          /* best-effort stop; state refresh below reflects reality */
        } finally {
          raceRevokeRef.current = false;
        }
        if (roomRef.current !== room || !mountedRef.current) return;
        refreshMediaState(room, true);
        pushToastRef.current('info', 'Someone else is already sharing.');
      })();
    },
    [refreshMediaState],
  );
  revokeRaceRef.current = revokeLocalScreenShareForRace;

  // ---- call finished / connection lost helpers (stable, ref-driven) ----

  const finishRemoteGone = useCallback(
    (room: Room, seq: number): void => {
      window.setTimeout(() => {
        if (roomRef.current !== room || opSeqRef.current !== seq) return;
        const current = callRef.current;
        if (current) {
          rememberClosedCall(current.id);
          playCallEndSound('ended', current.id);
          void apiEndCall(current.id).catch(() => undefined);
        }
        resetToIdle({ closeCallId: current?.id });
        if (mountedRef.current) pushToastRef.current('info', 'Call ended.');
      }, 0);
    },
    [playCallEndSound, rememberClosedCall, resetToIdle],
  );

  const finishConnectionLost = useCallback(
    (room: Room, seq: number): void => {
      if (roomRef.current !== room || opSeqRef.current !== seq) return;
      const current = callRef.current;
      if (current) {
        rememberClosedCall(current.id);
        playCallEndSound('ended', current.id);
        void apiEndCall(current.id).catch(() => undefined);
      }
      opSeqRef.current += 1;
      connectingCallIdRef.current = null;
      roomRef.current = null;
      detachRoomAudioControl();
      clearReconnectTimer();
      clearCallAudio();
      disposeRoom(room, true);
      clearMediaState();
      mediaRef.current = null;
      if (!mountedRef.current) return;
      actionPendingRef.current = false;
      setActionPending(false);
      setMutedState(false);
      setError(null);
      errorRef.current = null;
      setDisposition({ kind: 'connection-lost', message: 'Call ended — connection lost.' });
      commitPhase('ended');
      pushToastRef.current('info', 'Call ended.');
    },
    [
      clearCallAudio,
      clearMediaState,
      clearReconnectTimer,
      commitPhase,
      detachRoomAudioControl,
      disposeRoom,
      playCallEndSound,
      rememberClosedCall,
    ],
  );

  const finishConnectFailure = useCallback(
    (room: Room | null, seq: number, callId: string, err: unknown): void => {
      if (opSeqRef.current !== seq) return;
      // Invalidate any in-flight media step so it cannot overwrite this error.
      opSeqRef.current += 1;
      if (room && roomRef.current === room) {
        roomRef.current = null;
        detachRoomAudioControl();
        clearReconnectTimer();
        clearCallAudio();
        disposeRoom(room, true);
      }
      connectingCallIdRef.current = null;
      rememberClosedCall(callId);
      void apiEndCall(callId).catch(() => undefined);
      mediaRef.current = null;
      clearMediaState();
      if (!mountedRef.current) return;
      commitError(describeCallConnectError(err));
      commitPhase('error');
    },
    [
      clearCallAudio,
      clearMediaState,
      clearReconnectTimer,
      commitError,
      commitPhase,
      detachRoomAudioControl,
      disposeRoom,
      rememberClosedCall,
    ],
  );

  // ---- room listeners (bound before connect) ----

  const attachCallRoomListeners = useCallback(
    (room: Room, seq: number, callSession: Call): void => {
      const stillCurrent = (): boolean => roomRef.current === room && opSeqRef.current === seq;

      room.on(RoomEvent.ParticipantConnected, () => {
        if (stillCurrent()) refreshMediaState(room);
      });
      room.on(RoomEvent.ParticipantDisconnected, (participant) => {
        if (!stillCurrent()) return;
        detachAudioForIdentity(participant.identity);
        finishRemoteGone(room, seq);
      });
      room.on(RoomEvent.TrackSubscribed, (track, publication, participant) => {
        if (!stillCurrent()) return;
        if (track.kind === Track.Kind.Audio) {
          if (!isScreenShareAudio(publication, track)) {
            attachRemoteAudio(room, track, publication.trackSid ?? track.sid ?? '', participant.identity);
          }
        }
        refreshMediaState(room);
      });
      room.on(RoomEvent.TrackUnsubscribed, (track, publication) => {
        if (!stillCurrent()) return;
        if (track.kind === Track.Kind.Audio && !isScreenShareAudio(publication, track)) {
          detachRemoteAudio(track, publication.trackSid ?? track.sid);
        }
        if (publication.source === Track.Source.ScreenShare) {
          if (mountedRef.current) {
            setRemoteScreenTrack((previous) => (previous === track ? null : previous));
          }
          // LiveKit clears publication.track around this event; reconcile next tick.
          window.setTimeout(() => {
            if (roomRef.current === room) refreshMediaState(room);
          }, 0);
        } else {
          refreshMediaState(room);
        }
      });
      room.on(RoomEvent.TrackMuted, () => {
        if (stillCurrent()) refreshMediaState(room);
      });
      room.on(RoomEvent.TrackUnmuted, () => {
        if (stillCurrent()) refreshMediaState(room);
      });
      room.on(RoomEvent.TrackPublished, () => {
        if (stillCurrent()) refreshMediaState(room);
      });
      room.on(RoomEvent.TrackUnpublished, () => {
        if (stillCurrent()) refreshMediaState(room);
      });
      room.on(RoomEvent.LocalTrackPublished, () => {
        if (stillCurrent()) refreshMediaState(room);
      });
      room.on(RoomEvent.LocalTrackUnpublished, () => {
        if (stillCurrent()) refreshMediaState(room);
      });
      room.on(RoomEvent.ActiveSpeakersChanged, (speakers) => {
        if (!stillCurrent() || !mountedRef.current) return;
        const selfId = userRef.current.id;
        setRemoteSpeaking(speakers.some((speaker) => speaker.identity !== selfId));
      });
      room.on(RoomEvent.Reconnecting, () => {
        if (!stillCurrent()) return;
        if (phaseRef.current !== 'active') return;
        commitPhase('reconnecting');
        setRemoteSpeaking(false);
        clearReconnectTimer();
        reconnectTimerRef.current = window.setTimeout(() => {
          reconnectTimerRef.current = null;
          if (roomRef.current !== room || opSeqRef.current !== seq) return;
          if (phaseRef.current !== 'reconnecting') return;
          finishConnectionLost(room, seq);
        }, 10_000);
      });
      room.on(RoomEvent.Reconnected, () => {
        if (!stillCurrent()) return;
        clearReconnectTimer();
        if (phaseRef.current === 'reconnecting') {
          commitPhase('active');
          refreshMediaState(room);
        }
      });
      room.on(RoomEvent.ConnectionStateChanged, (state) => {
        if (!stillCurrent()) return;
        if (state === ConnectionState.Reconnecting && phaseRef.current === 'active') {
          commitPhase('reconnecting');
          setRemoteSpeaking(false);
          if (reconnectTimerRef.current === null) {
            reconnectTimerRef.current = window.setTimeout(() => {
              reconnectTimerRef.current = null;
              if (roomRef.current !== room || opSeqRef.current !== seq) return;
              if (phaseRef.current !== 'reconnecting') return;
              finishConnectionLost(room, seq);
            }, 10_000);
          }
        } else if (state === ConnectionState.Connected && phaseRef.current === 'reconnecting') {
          clearReconnectTimer();
          commitPhase('active');
          refreshMediaState(room);
        }
      });
      room.on(RoomEvent.Disconnected, () => {
        if (!stillCurrent()) return;
        window.setTimeout(() => {
          if (roomRef.current !== room || opSeqRef.current !== seq) return;
          if (phaseRef.current === 'connecting') {
            finishConnectFailure(room, seq, callSession.id, new Error('LiveKit disconnected while connecting'));
            return;
          }
          if (phaseRef.current === 'reconnecting') {
            finishConnectionLost(room, seq);
            return;
          }
          finishRemoteGone(room, seq);
        }, 0);
      });
    },
    [
      attachRemoteAudio,
      clearReconnectTimer,
      commitPhase,
      detachAudioForIdentity,
      detachRemoteAudio,
      finishConnectFailure,
      finishConnectionLost,
      finishRemoteGone,
      refreshMediaState,
    ],
  );

  // ---- connect media for an accepted call ----

  const connectCallMedia = useCallback(
    async (callSession: Call, media: CallMedia, _direction: CallDirection): Promise<void> => {
      // Exclusive media: never more than one LiveKit room.
      if (voiceRef.current.isVoiceActive) voiceRef.current.leave({ silent: true });
      teardownRoom();
      connectingCallIdRef.current = callSession.id;
      const seq = ++opSeqRef.current;
      const isStale = (): boolean => opSeqRef.current !== seq;
      const room = new Room(buildAudioRoomOptions());
      roomRef.current = room;
      unregisterAudioRoomRef.current?.();
      unregisterAudioRoomRef.current = registerActiveAudioRoom(room);
      attachCallRoomListeners(room, seq, callSession);
      mediaRef.current = media;
      commitPhase('connecting');

      try {
        try {
          await room.connect(media.url, media.token);
        } catch (err) {
          if (!isStale() && !isSessionExpiredError(err)) finishConnectFailure(room, seq, callSession.id, err);
          return;
        }
        if (isStale() || roomRef.current !== room) return;

        void room.startAudio().catch(() => undefined);

        // Explicit consent happened on Start call / Accept; enable mic only now.
        try {
          await room.localParticipant.setMicrophoneEnabled(true);
        } catch (err) {
          if (isStale() || isSessionExpiredError(err)) return;
          if (roomRef.current === room) {
            roomRef.current = null;
            detachRoomAudioControl();
            clearReconnectTimer();
            clearCallAudio();
            disposeRoom(room, true);
          }
          connectingCallIdRef.current = null;
          clearMediaState();
          if (!mountedRef.current) return;
          // Keep the accepted call alive for Try again / End call; never half-connected.
          commitError(describeCallMicError(err));
          commitPhase('error');
          return;
        }
        if (isStale() || roomRef.current !== room) return;

        let nextCameraOn = false;
        let nextCameraAvailable = true;
        let nextCameraNotice: string | null = null;
        if (callSession.video) {
          try {
            await room.localParticipant.setCameraEnabled(true);
            nextCameraOn = room.localParticipant.isCameraEnabled;
            if (!nextCameraOn) {
              nextCameraAvailable = false;
              nextCameraNotice = 'Camera unavailable — audio only.';
            }
          } catch {
            nextCameraOn = false;
            nextCameraAvailable = false;
            nextCameraNotice = 'Camera unavailable — audio only.';
          }
        }
        if (isStale() || roomRef.current !== room) return;

        commitCameraAvailable(nextCameraAvailable);
        if (mountedRef.current) {
          setCameraNotice(nextCameraNotice);
          setActionError(null);
          setDisposition(null);
        }
        commitMuted(false);
        commitCameraOn(nextCameraOn);
        connectedAtRef.current = Date.now();
        mediaRef.current = null; // token no longer needed once media is flowing
        connectingCallIdRef.current = null;
        refreshMediaState(room);
        commitPhase('active');
        if (mountedRef.current) setDurationSeconds(0);
      } catch (err) {
        if (isStale() || isSessionExpiredError(err)) return;
        finishConnectFailure(room, seq, callSession.id, err);
      }
    },
    [
      attachCallRoomListeners,
      clearCallAudio,
      clearMediaState,
      clearReconnectTimer,
      commitCameraAvailable,
      commitCameraOn,
      commitError,
      commitMuted,
      commitPhase,
      detachRoomAudioControl,
      disposeRoom,
      finishConnectFailure,
      refreshMediaState,
      teardownRoom,
    ],
  );

  // ---- local actions ----

  const startCall = useCallback(
    async (target: PublicUser, wantsVideo: boolean): Promise<void> => {
      if (startingRef.current || phaseRef.current !== 'idle') return;
      if (cooldownUntilRef.current !== null && Date.now() < cooldownUntilRef.current) return;
      const focused = document.activeElement;
      invokerFocusRef.current = focused instanceof HTMLElement && focused !== document.body ? focused : null;
      startingRef.current = true;
      if (mountedRef.current) setStarting(true);
      // Calls and voice channels are mutually exclusive: leave voice first.
      if (voiceRef.current.isVoiceActive) voiceRef.current.leave({ silent: true });
      const callerSidePeer = peerFromUser(target);
      peerCache.set(target.id, callerSidePeer);
      try {
        const response = await apiStartCall(target.id, wantsVideo);
        if (!mountedRef.current || phaseRef.current !== 'idle') return;
        teardownRoom();
        mediaRef.current = response.media;
        commitCall(response.call);
        commitDirection('outgoing');
        commitPeer(callerSidePeer);
        videoRef.current = response.call.video;
        setVideo(response.call.video);
        commitError(null);
        setError(null);
        setDisposition(null);
        setActionError(null);
        commitPhase('outgoing');
      } catch (err) {
        if (isSessionExpiredError(err) || !mountedRef.current) return;
        const copy = describeStartCallError(err, {
          username: target.username,
          display_name: target.display_name,
        });
        if (copy.cooldownSecs !== null && copy.cooldownSecs > 0) {
          const until = Date.now() + copy.cooldownSecs * 1000;
          cooldownUntilRef.current = until;
          setClockNow(Date.now());
          setCooldownUntil(until);
        }
        pushToastRef.current(copy.tone === 'warning' ? 'info' : 'error', copy.message);
      } finally {
        startingRef.current = false;
        if (mountedRef.current) setStarting(false);
      }
    },
    [commitCall, commitDirection, commitError, commitPeer, commitPhase, teardownRoom],
  );

  const accept = useCallback(async (): Promise<void> => {
    if (actionPendingRef.current) return;
    const current = callRef.current;
    if (phaseRef.current !== 'incoming' || !current) return;
    const seeded = seededCallIdRef.current === current.id;
    actionPendingRef.current = true;
    if (mountedRef.current) {
      setActionPending(true);
      setActionError(null);
    }
    // Exclusive media: leave voice before accepting the call.
    if (voiceRef.current.isVoiceActive) voiceRef.current.leave({ silent: true });
    try {
      const response = await apiAcceptCall(current.id);
      if (!mountedRef.current || callRef.current?.id !== current.id) return;
      mediaRef.current = response.media;
      commitCall(response.call);
      videoRef.current = response.call.video;
      setVideo(response.call.video);
      commitError(null);
      setError(null);
      actionPendingRef.current = false;
      setActionPending(false);
      commitPhase('connecting');
      void connectCallMedia(response.call, response.media, 'incoming');
    } catch (err) {
      if (isSessionExpiredError(err) || !mountedRef.current || callRef.current?.id !== current.id) return;
      const copy = describeCallActionError(err, 'accept');
      actionPendingRef.current = false;
      setActionPending(false);
      if (copy.stale) {
        const ended =
          seeded && err instanceof ApiError && (err.status === 404 || err.status === 409);
        playCallEndSound('ended', current.id);
        resetToIdle({ closeCallId: current.id });
        pushToastRef.current(
          copy.tone === 'warning' ? 'info' : 'error',
          ended ? 'This call has ended.' : copy.message,
        );
      } else {
        setActionError(copy.message);
      }
    }
  }, [commitCall, commitError, commitPhase, connectCallMedia, playCallEndSound, resetToIdle]);

  const decline = useCallback(async (): Promise<void> => {
    if (actionPendingRef.current) return;
    const current = callRef.current;
    if (phaseRef.current !== 'incoming' || !current) return;
    const seeded = seededCallIdRef.current === current.id;
    actionPendingRef.current = true;
    playCallEndSound('ended', current.id);
    resetToIdle({ closeCallId: current.id });
    try {
      await apiDeclineCall(current.id);
    } catch (err) {
      if (
        seeded &&
        err instanceof ApiError &&
        (err.status === 404 || err.status === 409)
      ) {
        pushToastRef.current('info', 'This call has ended.');
      } else if (!isSessionExpiredError(err)) {
        /* best effort: the caller's ring timeout still resolves the call */
      }
    }
  }, [playCallEndSound, resetToIdle]);

  const cancel = useCallback(async (): Promise<void> => {
    if (actionPendingRef.current) return;
    const current = callRef.current;
    if (phaseRef.current !== 'outgoing' || !current) return;
    actionPendingRef.current = true;
    playCallEndSound('ended', current.id);
    resetToIdle({ closeCallId: current.id });
    try {
      await apiCancelCall(current.id);
    } catch (err) {
      if (!isSessionExpiredError(err)) {
        /* best effort: server ring timeout still ends the call */
      }
    }
  }, [playCallEndSound, resetToIdle]);

  const endCall = useCallback((): void => {
    const currentPhase = phaseRef.current;
    if (currentPhase === 'idle') return;
    if (currentPhase === 'incoming') {
      void decline();
      return;
    }
    if (currentPhase === 'outgoing') {
      void cancel();
      return;
    }
    const current = callRef.current;
    playCallEndSound('ended', current?.id);
    resetToIdle({ closeCallId: current?.id });
    if (current) {
      void apiEndCall(current.id).catch(() => undefined);
    }
  }, [cancel, decline, playCallEndSound, resetToIdle]);

  const dismissError = useCallback((): void => {
    if (phaseRef.current !== 'error') return;
    const current = callRef.current;
    if (current) {
      if (!closedCallIdsRef.current.has(current.id)) {
        rememberClosedCall(current.id);
        void apiEndCall(current.id).catch(() => undefined);
      }
    }
    resetToIdle({ closeCallId: current?.id });
  }, [rememberClosedCall, resetToIdle]);

  const closeEnded = useCallback((): void => {
    if (phaseRef.current !== 'ended') return;
    const current = callRef.current;
    resetToIdle({ closeCallId: current?.id });
  }, [resetToIdle]);

  const retryMedia = useCallback((): void => {
    if (phaseRef.current !== 'error') return;
    const current = callRef.current;
    const media = mediaRef.current;
    const fail = errorRef.current;
    if (!current || !media || !fail?.retryable) return;
    commitError(null);
    setError(null);
    commitPhase('connecting');
    void connectCallMedia(current, media, directionRef.current ?? 'outgoing');
  }, [commitError, commitPhase, connectCallMedia]);

  const toggleMute = useCallback((): void => {
    const room = roomRef.current;
    if (!room || phaseRef.current !== 'active') return;
    const nextMuted = !mutedRef.current;
    void (async () => {
      try {
        await room.localParticipant.setMicrophoneEnabled(!nextMuted);
        if (roomRef.current !== room) return;
        commitMuted(nextMuted);
        playSound('ui.toggle');
      } catch (err) {
        if (roomRef.current !== room || isSessionExpiredError(err)) return;
        pushToastRef.current('error', "Couldn't change your microphone. Try again.");
      }
    })();
  }, [commitMuted]);

  const toggleCamera = useCallback((): void => {
    const room = roomRef.current;
    if (!room || phaseRef.current !== 'active' || !videoRef.current || !cameraAvailableRef.current) return;
    const nextOn = !cameraOnRef.current;
    void (async () => {
      try {
        await room.localParticipant.setCameraEnabled(nextOn);
        if (roomRef.current !== room) return;
        commitCameraOn(room.localParticipant.isCameraEnabled);
        refreshMediaState(room);
        playSound('ui.toggle');
      } catch (err) {
        if (roomRef.current !== room || isSessionExpiredError(err)) return;
        pushToastRef.current(
          'error',
          nextOn
            ? 'Camera access is blocked. Allow camera access in your device settings.'
            : "Couldn't change your camera. Try again.",
        );
        refreshMediaState(room);
      }
    })();
  }, [commitCameraOn, refreshMediaState]);

  // ---- screen share (explicit user gesture only; video-only capture) ----

  const startScreenShare = useCallback((): void => {
    const room = roomRef.current;
    if (!room || phaseRef.current !== 'active') return;
    if (!isScreenShareSupported()) return;
    if (screenShareStartingRef.current || localScreenSharingRef.current) return;
    if (remoteScreenSharingRef.current) return;
    screenShareStartingRef.current = true;
    const op = ++screenShareOpRef.current;
    if (mountedRef.current) setScreenShareStarting(true);
    // Called synchronously inside the click gesture so getDisplayMedia keeps
    // the user activation it requires.
    void (async () => {
      try {
        await room.localParticipant.setScreenShareEnabled(true, SCREEN_SHARE_CAPTURE_OPTIONS);
        if (roomRef.current !== room) {
          stopLocalScreenShareBestEffort(room);
          return;
        }
        refreshMediaState(room);
      } catch (err) {
        if (roomRef.current !== room || isSessionExpiredError(err)) return;
        if (isScreenShareCancelError(err)) return;
        pushToastRef.current('error', "Couldn't share your screen. Try again.");
        refreshMediaState(room);
      } finally {
        if (op === screenShareOpRef.current) {
          screenShareStartingRef.current = false;
          if (mountedRef.current) setScreenShareStarting(false);
        }
      }
    })();
  }, [refreshMediaState]);

  const stopScreenShare = useCallback((): void => {
    const room = roomRef.current;
    if (!room || !localScreenSharingRef.current) return;
    screenShareOpRef.current += 1;
    screenShareStartingRef.current = false;
    if (mountedRef.current) setScreenShareStarting(false);
    void (async () => {
      try {
        await room.localParticipant.setScreenShareEnabled(false);
      } catch {
        /* best-effort stop; refreshMediaState below reflects reality */
      }
      if (roomRef.current === room && mountedRef.current) refreshMediaState(room);
    })();
  }, [refreshMediaState]);

  // ---- realtime call events (best-effort; REST/local actions are source of truth) ----

  function handleRealtimeEvent(event: RealtimeClientEvent): void {
    switch (event.type) {
      case 'call.ring': {
        if (event.calleeId !== user.id || event.callerId === user.id) return;
        if (closedCallIdsRef.current.has(event.callId)) return;
        if (phaseRef.current !== 'idle' || startingRef.current) {
          if (callRef.current?.id !== event.callId) {
            void apiDeclineCall(event.callId).catch(() => undefined);
          }
          return;
        }
        const ringingCall: Call = {
          id: event.callId,
          caller_id: event.callerId,
          callee_id: event.calleeId,
          video: event.video,
          state: 'ringing',
          created_at: new Date().toISOString(),
          accepted_at: null,
        };
        opSeqRef.current += 1;
        teardownRoom();
        mediaRef.current = null;
        invokerFocusRef.current = null;
        commitCall(ringingCall);
        commitDirection('incoming');
        commitPeer(peerCache.get(event.callerId) ?? fallbackPeer(event.callerId));
        videoRef.current = event.video;
        setVideo(event.video);
        commitError(null);
        setError(null);
        setDisposition(null);
        setActionError(null);
        setOutgoingRinging(false);
        actionPendingRef.current = false;
        setActionPending(false);
        commitPhase('incoming');
        if (!peerCache.has(event.callerId)) {
          void fetchCallPeer(event.callerId).then((resolved) => {
            if (!resolved || !mountedRef.current) return;
            if (callRef.current?.id === event.callId && peerRef.current?.id === event.callerId) {
              commitPeer(resolved);
            }
          });
        }
        break;
      }
      case 'call.accepted': {
        if (closedCallIdsRef.current.has(event.callId)) return;
        const current = callRef.current;
        if (!current || current.id !== event.callId) return;
        if (directionRef.current !== 'outgoing' || phaseRef.current !== 'outgoing') return;
        const media = mediaRef.current;
        if (!media || connectingCallIdRef.current === event.callId) return;
        const acceptedCall: Call = {
          ...current,
          state: 'accepted',
          accepted_at: current.accepted_at ?? new Date().toISOString(),
        };
        commitCall(acceptedCall);
        commitPhase('connecting');
        void connectCallMedia(acceptedCall, media, 'outgoing');
        break;
      }
      case 'call.declined': {
        if (closedCallIdsRef.current.has(event.callId)) return;
        const current = callRef.current;
        if (!current || current.id !== event.callId) return;
        if (directionRef.current === 'outgoing' && phaseRef.current === 'outgoing') {
          rememberClosedCall(event.callId);
          playCallEndSound('ended', event.callId);
          resetToIdle({ closeCallId: event.callId });
          pushToastRef.current('info', 'Call declined.');
        }
        break;
      }
      case 'call.ended': {
        if (closedCallIdsRef.current.has(event.callId)) return;
        const current = callRef.current;
        if (!current || current.id !== event.callId) return;
        const currentPhase = phaseRef.current;
        const peerName = peerRef.current?.displayName;
        rememberClosedCall(event.callId);
        if (currentPhase === 'incoming') {
          playCallEndSound(
            event.reason === 'cancelled' || event.reason === 'timeout' ? 'missed' : 'ended',
            event.callId,
          );
          resetToIdle({ closeCallId: event.callId });
          if (event.reason === 'cancelled' || event.reason === 'timeout') {
            pushToastRef.current('info', peerName ? `Missed call from ${peerName}.` : 'Missed call.');
          } else {
            pushToastRef.current('info', 'Call ended.');
          }
          return;
        }
        if (currentPhase === 'outgoing') {
          playCallEndSound(event.reason === 'timeout' ? 'missed' : 'ended', event.callId);
          resetToIdle({ closeCallId: event.callId });
          if (event.reason === 'timeout') pushToastRef.current('info', 'No answer.');
          else if (event.reason === 'declined') pushToastRef.current('info', 'Call declined.');
          else pushToastRef.current('info', 'Call ended.');
          return;
        }
        // connecting / active / reconnecting / error / ended — the accepted call ended remotely.
        // A blocked-microphone error keeps its Try again / End call actions visible
        // until the user resolves it, even if the peer already hung up.
        if (currentPhase === 'error' && errorRef.current?.retryable) {
          playCallEndSound('ended', event.callId);
          return;
        }
        playCallEndSound('ended', event.callId);
        resetToIdle({ closeCallId: event.callId });
        pushToastRef.current('info', 'Call ended.');
        break;
      }
      default:
        break;
    }
  }

  const realtimeHandlerRef = useRef<(event: RealtimeClientEvent) => void>(() => undefined);
  realtimeHandlerRef.current = handleRealtimeEvent;

  useEffect(() => {
    return subscribe((event) => realtimeHandlerRef.current(event));
  }, [subscribe]);

  // ---- Cordial Tones: call-active gating, ringtone/ringback loops, connected cue ----

  useEffect(() => {
    const active =
      phase === 'incoming' ||
      phase === 'outgoing' ||
      phase === 'connecting' ||
      phase === 'active' ||
      phase === 'reconnecting' ||
      phase === 'error';
    setCallActive(active);
  }, [phase]);

  useEffect(() => {
    return () => {
      setCallActive(false);
    };
  }, []);

  useEffect(() => {
    let stopLoop: (() => void) | null = null;
    try {
      if (phase === 'incoming') stopLoop = startCallTone('incoming');
      else if (phase === 'outgoing') stopLoop = startCallTone('outgoing');
    } catch {
      stopLoop = null;
    }
    return () => {
      if (!stopLoop) return;
      try {
        stopLoop();
      } catch {
        /* audio is best-effort */
      }
    };
  }, [phase]);

  useEffect(() => {
    if (phase === 'idle') {
      connectedSoundCallRef.current = null;
      return;
    }
    if (phase !== 'active') return;
    const callId = callRef.current?.id ?? null;
    if (!callId || connectedSoundCallRef.current === callId) return;
    connectedSoundCallRef.current = callId;
    playSound('call.connected');
  }, [phase]);

  // ---- seeded incoming call from a push notification click ----
  // URL: /?call=<uuid>&from=<caller_id>&video=0|1. Runs once the authenticated
  // workspace (and CallsProvider) is mounted; clears the query so reloads do
  // not re-ring. A later WS call.ring for the same id is ignored by the
  // incoming-phase guard above; a ~35 s fallback dismisses if no server event
  // arrives.
  useEffect(() => {
    if (typeof window === 'undefined') return;
    let params: URLSearchParams;
    try {
      params = new URLSearchParams(window.location.search);
    } catch {
      return;
    }
    const rawCall = params.get('call');
    const rawFrom = params.get('from');
    const uuidPattern = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
    if (!rawCall || !rawFrom || !uuidPattern.test(rawCall) || !uuidPattern.test(rawFrom)) return;
    const callId = rawCall;
    const callerId = rawFrom;
    const wantsVideo = params.get('video') === '1';
    try {
      window.history.replaceState({}, '', window.location.pathname);
    } catch {
      /* ignore history restrictions */
    }
    if (closedCallIdsRef.current.has(callId)) return;
    // Busy locally (another incoming/outgoing/active call or starting): ignore.
    if (phaseRef.current !== 'idle' || startingRef.current) return;

    const seededPeer: CallPeer = {
      id: callerId,
      displayName: 'Someone',
      username: null,
      avatarUrl: null,
      isFallback: true,
    };
    const seededCall: Call = {
      id: callId,
      caller_id: callerId,
      callee_id: user.id,
      video: wantsVideo,
      state: 'ringing',
      created_at: new Date().toISOString(),
      accepted_at: null,
    };
    opSeqRef.current += 1;
    teardownRoom();
    mediaRef.current = null;
    invokerFocusRef.current = null;
    seededCallIdRef.current = callId;
    commitCall(seededCall);
    commitDirection('incoming');
    commitPeer(peerCache.get(callerId) ?? seededPeer);
    videoRef.current = wantsVideo;
    setVideo(wantsVideo);
    commitError(null);
    setError(null);
    setDisposition(null);
    setActionError(null);
    setOutgoingRinging(false);
    actionPendingRef.current = false;
    setActionPending(false);
    commitPhase('incoming');

    if (seededTimeoutRef.current !== null) window.clearTimeout(seededTimeoutRef.current);
    seededTimeoutRef.current = window.setTimeout(() => {
      seededTimeoutRef.current = null;
      if (callRef.current?.id !== callId || phaseRef.current !== 'incoming') return;
      rememberClosedCall(callId);
      playCallEndSound('missed', callId);
      resetToIdle({ closeCallId: callId });
      pushToastRef.current('info', 'Missed call.');
    }, 35_000);

    if (!peerCache.has(callerId)) {
      void fetchCallPeer(callerId).then((resolved) => {
        if (!resolved || !mountedRef.current) return;
        if (callRef.current?.id === callId && peerRef.current?.id === callerId) {
          commitPeer(resolved);
        }
      });
    }
    // The query is cleared above, so StrictMode's second effect run is a no-op.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [user.id, playCallEndSound]);

  // ---- outgoing ringing copy timer ----

  useEffect(() => {
    if (phase !== 'outgoing') {
      setOutgoingRinging(false);
      return;
    }
    setOutgoingRinging(false);
    const timer = window.setTimeout(() => setOutgoingRinging(true), 700);
    return () => window.clearTimeout(timer);
  }, [phase]);

  // ---- active call duration timer (not announced each second) ----

  useEffect(() => {
    if (phase !== 'active' && phase !== 'reconnecting') return;
    if (connectedAtRef.current === null) connectedAtRef.current = Date.now();
    const tick = (): void => {
      setDurationSeconds(Math.max(0, Math.floor((Date.now() - (connectedAtRef.current ?? Date.now())) / 1000)));
    };
    tick();
    const timer = window.setInterval(tick, 1000);
    return () => window.clearInterval(timer);
  }, [phase]);

  // ---- ended disposition auto-dismiss ----

  useEffect(() => {
    if (phase !== 'ended') return;
    const timer = window.setTimeout(() => {
      if (phaseRef.current === 'ended') {
        const current = callRef.current;
        resetToIdle({ closeCallId: current?.id });
      }
    }, 2000);
    return () => window.clearTimeout(timer);
  }, [phase, resetToIdle]);

  // ---- start-call 429 Retry-After countdown ----

  useEffect(() => {
    if (cooldownUntil === null) return;
    const tick = (): void => setClockNow(Date.now());
    tick();
    const timer = window.setInterval(tick, 1000);
    return () => window.clearInterval(timer);
  }, [cooldownUntil]);

  useEffect(() => {
    if (cooldownUntil === null) return;
    if (cooldownUntil <= clockNow) {
      cooldownUntilRef.current = null;
      setCooldownUntil(null);
    }
  }, [cooldownUntil, clockNow]);

  // ---- unmount: release room/tracks; best-effort end of an accepted call ----

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      opSeqRef.current += 1;
      clearReconnectTimer();
      if (seededTimeoutRef.current !== null) {
        window.clearTimeout(seededTimeoutRef.current);
        seededTimeoutRef.current = null;
      }
      seededCallIdRef.current = null;
      const current = callRef.current;
      if (current && (phaseRef.current === 'active' || phaseRef.current === 'connecting' || phaseRef.current === 'reconnecting')) {
        void apiEndCall(current.id).catch(() => undefined);
      }
      const room = roomRef.current;
      roomRef.current = null;
      detachRoomAudioControl();
      clearCallAudio();
      if (room) disposeRoom(room, true);
      mediaRef.current = null;
    };
  }, [clearCallAudio, clearReconnectTimer, detachRoomAudioControl, disposeRoom]);

  const inProgress =
    phase === 'incoming' || phase === 'outgoing' || phase === 'connecting' || phase === 'active' || phase === 'reconnecting';
  const blocksVoice = inProgress || starting;
  const screenShareSupported = isScreenShareSupported();
  const cooldownRemaining =
    cooldownUntil === null ? 0 : Math.max(0, Math.ceil((cooldownUntil - clockNow) / 1000));

  const value = useMemo<CallsController>(
    () => ({
      phase,
      call,
      direction,
      peer,
      video,
      muted,
      cameraOn,
      cameraAvailable,
      cameraNotice,
      durationSeconds,
      error,
      disposition,
      actionError,
      outgoingRinging,
      actionPending,
      starting,
      inProgress,
      blocksVoice,
      cooldownRemaining,
      remoteSpeaking,
      remoteMuted,
      remoteVideoTrack,
      localVideoTrack,
      screenShareSupported,
      localScreenSharing,
      remoteScreenSharing,
      localScreenTrack,
      remoteScreenTrack,
      remoteScreenSharerName: remoteScreenSharing ? (peer?.displayName ?? 'Someone') : null,
      screenShareStarting,
      startScreenShare,
      stopScreenShare,
      invokerFocus: invokerFocusRef.current,
      startCall,
      accept,
      decline,
      cancel,
      endCall,
      dismissError,
      closeEnded,
      retryMedia,
      toggleMute,
      toggleCamera,
    }),
    [
      phase,
      call,
      direction,
      peer,
      video,
      muted,
      cameraOn,
      cameraAvailable,
      cameraNotice,
      durationSeconds,
      error,
      disposition,
      actionError,
      outgoingRinging,
      actionPending,
      starting,
      inProgress,
      blocksVoice,
      cooldownRemaining,
      remoteSpeaking,
      remoteMuted,
      remoteVideoTrack,
      localVideoTrack,
      screenShareSupported,
      localScreenSharing,
      remoteScreenSharing,
      localScreenTrack,
      remoteScreenTrack,
      screenShareStarting,
      startScreenShare,
      stopScreenShare,
      startCall,
      accept,
      decline,
      cancel,
      endCall,
      dismissError,
      closeEnded,
      retryMedia,
      toggleMute,
      toggleCamera,
    ],
  );

  return (
    <CallContext.Provider value={value}>
      {children}
      <CallOverlay />
    </CallContext.Provider>
  );
}

export function useCalls(): CallsController {
  const context = useContext(CallContext);
  if (!context) {
    throw new Error('useCalls must be used inside <CallsProvider>.');
  }
  return context;
}
