// Voice connection manager (Phase 6).
//
// Single active voice connection state machine:
//   idle → joining (REST token → LiveKit Room.connect → mic enable) →
//   connected ⇄ reconnecting (LiveKit auto-reconnect) → idle on Leave.
// Failures surface as `error` with clear, retryable copy; a half-connected
// room is always torn down before entering the error state.
//
// Consent rule: the microphone is NEVER requested automatically. `join()` is
// only invoked from an explicit Join voice / Switch here / Try again click;
// the order is POST token → Room.connect → setMicrophoneEnabled(true), so the
// OS mic prompt appears only after that deliberate action.
//
// Deafen is local only: it mutes every remote audio element and mutes the
// local microphone, remembering whether the mic was muted before deafening so
// that undeafening restores the previous mic state.
//
// Cleanup: all room listeners, remote audio elements and tracks are released
// on leave, forced disconnect, session end (workspace unmount) or failure.

import { useCallback, useEffect, useRef, useState } from 'react';
import {
  ConnectionState,
  Room,
  RoomEvent,
  Track,
  type Participant,
} from 'livekit-client';
import type { PublicUser } from '../../lib/auth-api';
import { parseUserEnvelope } from '../../lib/auth-api';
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
import { playSound } from '../../lib/sounds';
import { authedRequest } from '../auth/session';
import {
  joinVoiceChannel,
  looksLikeUuid,
  type VoiceParticipant,
} from '../../lib/voice';
import {
  describeVoiceConnectError,
  describeVoiceDisconnectedError,
  describeVoiceJoinError,
  describeVoiceMicError,
  isSessionExpiredError,
  type VoiceFailure,
} from '../auth/error-copy';
import type { ToastTone } from '../../components/Toast';
import { useRealtime } from '../realtime/RealtimeProvider';
import {
  buildVoiceRoster,
  shortIdentity,
  type VoiceLiveParticipant,
  type VoiceRosterMember,
} from './roster';

export type VoiceConnectionStatus = 'idle' | 'joining' | 'connected' | 'reconnecting' | 'error';

export interface VoiceTarget {
  channelId: string;
  channelName: string;
  communityId: string;
  communityName: string;
}

export interface UseVoiceOptions {
  user: PublicUser;
  friends: PublicUser[];
  pushToast: (tone: ToastTone, message: string) => void;
}

export interface VoiceController {
  status: VoiceConnectionStatus;
  target: VoiceTarget | null;
  error: VoiceFailure | null;
  muted: boolean;
  deafened: boolean;
  /** Seconds remaining on a 429 Retry-After countdown (0 when inactive). */
  cooldownRemaining: number;
  /** True while an attempt/connection is active (includes error + target). */
  isVoiceActive: boolean;
  /** True when this browser exposes getDisplayMedia (share control hidden otherwise). */
  screenShareSupported: boolean;
  localSharingScreen: boolean;
  remoteScreenSharing: boolean;
  localScreenTrack: Track | null;
  remoteScreenTrack: Track | null;
  remoteScreenSharerName: string | null;
  remoteScreenSharerIdentity: string | null;
  screenShareStarting: boolean;
  startScreenShare: () => void;
  stopScreenShare: () => void;
  join: (
    channel: { id: string; name: string },
    community: { id: string; name: string },
  ) => Promise<void>;
  leave: (options?: { silent?: boolean }) => void;
  retry: () => void;
  dismissError: () => void;
  toggleMute: () => void;
  toggleDeafen: () => void;
  getRoster: (channelId: string) => VoiceRosterMember[];
  participantCountFor: (channelId: string) => number;
  hasSpeakingFor: (channelId: string) => boolean;
}

interface LiveAudioEntry {
  track: Track;
  element: HTMLMediaElement;
  identity: string;
}

const AUDIO_ATTR = 'data-vimto-voice-audio';

function isAbortLike(error: unknown): boolean {
  return (
    (error instanceof DOMException && error.name === 'AbortError') ||
    (error instanceof Error && error.name === 'AbortError')
  );
}

function sameIdentitySet(a: ReadonlySet<string>, b: ReadonlySet<string>): boolean {
  if (a.size !== b.size) return false;
  for (const value of a) {
    if (!b.has(value)) return false;
  }
  return true;
}

export function useVoice({ user, friends, pushToast }: UseVoiceOptions): VoiceController {
  const { voiceStates, subscribe } = useRealtime();

  const [status, setStatus] = useState<VoiceConnectionStatus>('idle');
  const statusRef = useRef<VoiceConnectionStatus>('idle');
  const [target, setTarget] = useState<VoiceTarget | null>(null);
  const targetRef = useRef<VoiceTarget | null>(null);
  const [error, setError] = useState<VoiceFailure | null>(null);

  const [muted, setMutedState] = useState(false);
  const mutedRef = useRef(false);
  const previousMutedRef = useRef(false);
  const [deafened, setDeafenedState] = useState(false);
  const deafenedRef = useRef(false);

  const [liveParticipants, setLiveParticipants] = useState<VoiceLiveParticipant[]>([]);
  const [activeSpeakerIds, setActiveSpeakerIds] = useState<ReadonlySet<string>>(() => new Set<string>());
  const [knownUsers, setKnownUsers] = useState<Record<string, PublicUser>>({});
  const knownUsersRef = useRef<Record<string, PublicUser>>({});
  knownUsersRef.current = knownUsers;

  const [localSharingScreen, setLocalSharingScreen] = useState(false);
  const localSharingRef = useRef(false);
  const [localScreenTrack, setLocalScreenTrack] = useState<Track | null>(null);
  const [remoteScreenSharing, setRemoteScreenSharing] = useState(false);
  const remoteScreenSharingRef = useRef(false);
  const [remoteScreenTrack, setRemoteScreenTrack] = useState<Track | null>(null);
  const [remoteScreenSharerName, setRemoteScreenSharerName] = useState<string | null>(null);
  const [remoteScreenSharerIdentity, setRemoteScreenSharerIdentity] = useState<string | null>(null);
  const [sharingScreenIds, setSharingScreenIds] = useState<ReadonlySet<string>>(() => new Set<string>());
  const sharingScreenIdsRef = useRef<ReadonlySet<string>>(new Set<string>());
  const [screenShareStarting, setScreenShareStarting] = useState(false);
  const screenShareStartingRef = useRef(false);
  const screenShareOpRef = useRef(0);
  const raceRevokeRef = useRef(false);

  const [cooldownUntil, setCooldownUntil] = useState<number | null>(null);
  const cooldownUntilRef = useRef<number | null>(null);
  const [clockNow, setClockNow] = useState<number>(() => Date.now());

  const roomRef = useRef<Room | null>(null);
  const unregisterAudioRoomRef = useRef<(() => void) | null>(null);
  const audioEntriesRef = useRef<Map<string, LiveAudioEntry>>(new Map());
  const opSeqRef = useRef(0);
  const abortRef = useRef<AbortController | null>(null);
  const mountedRef = useRef(true);
  const attemptedUserFetchRef = useRef<Set<string>>(new Set());
  const pushToastRef = useRef(pushToast);
  pushToastRef.current = pushToast;

  // ---- primitive commit helpers (refs stay synchronous for event handlers) ----

  const commitStatus = useCallback((next: VoiceConnectionStatus): void => {
    statusRef.current = next;
    if (mountedRef.current) setStatus(next);
  }, []);

  const commitTarget = useCallback((next: VoiceTarget | null): void => {
    targetRef.current = next;
    if (mountedRef.current) setTarget(next);
  }, []);

  const commitMuted = useCallback((next: boolean): void => {
    mutedRef.current = next;
    if (mountedRef.current) setMutedState(next);
  }, []);

  const commitDeafened = useCallback((next: boolean): void => {
    deafenedRef.current = next;
    if (mountedRef.current) setDeafenedState(next);
  }, []);

  const setCooldown = useCallback((until: number | null): void => {
    cooldownUntilRef.current = until;
    if (mountedRef.current) {
      setClockNow(Date.now());
      setCooldownUntil(until);
    }
  }, []);

  // ---- remote audio elements (hidden but playing; audio only, no video) ----

  const detachEntry = useCallback((entry: LiveAudioEntry): void => {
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

  const clearAudioElements = useCallback((): void => {
    for (const entry of audioEntriesRef.current.values()) detachEntry(entry);
    audioEntriesRef.current.clear();
  }, [detachEntry]);

  const applyDeafenToAudio = useCallback((deafen: boolean): void => {
    for (const entry of audioEntriesRef.current.values()) {
      entry.element.muted = deafen;
      try {
        entry.element.volume = deafen ? 0 : 1;
      } catch {
        /* ignore */
      }
    }
  }, []);

  const attachRemoteAudio = useCallback(
    (room: Room, track: Track, trackSid: string, identity: string): void => {
      if (roomRef.current !== room) return;
      if (track.kind !== Track.Kind.Audio) return; // remote video is never attached as audio
      if (isScreenShareAudio(undefined, track)) return; // screen share is video-only
      const key = trackSid || `${identity}:audio`;
      if (audioEntriesRef.current.has(key)) return;
      const element = track.attach();
      element.autoplay = true;
      element.setAttribute('playsinline', 'true');
      element.setAttribute(AUDIO_ATTR, identity);
      element.style.display = 'none';
      element.muted = deafenedRef.current;
      try {
        element.volume = deafenedRef.current ? 0 : 1;
      } catch {
        /* ignore */
      }
      document.body.appendChild(element);
      audioEntriesRef.current.set(key, { track, element, identity });
      if (!deafenedRef.current) {
        void element.play?.().catch(() => undefined);
      }
    },
    [],
  );

  const detachRemoteAudio = useCallback(
    (track: Track, trackSid?: string): void => {
      for (const [key, entry] of Array.from(audioEntriesRef.current.entries())) {
        if (entry.track === track || (trackSid && key === trackSid)) {
          detachEntry(entry);
          audioEntriesRef.current.delete(key);
        }
      }
    },
    [detachEntry],
  );

  const detachAudioForIdentity = useCallback(
    (identity: string): void => {
      for (const [key, entry] of Array.from(audioEntriesRef.current.entries())) {
        if (entry.identity === identity) {
          detachEntry(entry);
          audioEntriesRef.current.delete(key);
        }
      }
    },
    [detachEntry],
  );

  // ---- room helpers ----

  const buildLiveParticipants = useCallback((room: Room): VoiceLiveParticipant[] => {
    const participants: VoiceLiveParticipant[] = [];
    const add = (participant: Participant, isLocal: boolean): void => {
      const joinedAt = participant.joinedAt ? new Date(participant.joinedAt).toISOString() : null;
      participants.push({
        identity: participant.identity,
        name: participant.name ?? null,
        isLocal,
        isMuted: isLocal
          ? mutedRef.current || deafenedRef.current || !participant.isMicrophoneEnabled
          : !participant.isMicrophoneEnabled,
        joinedAt,
      });
    };
    add(room.localParticipant, true);
    for (const remote of room.remoteParticipants.values()) add(remote, false);
    return participants;
  }, []);

  const syncRoomParticipants = useCallback(
    (room: Room): void => {
      if (roomRef.current !== room || !mountedRef.current) return;
      setLiveParticipants(buildLiveParticipants(room));
    },
    [buildLiveParticipants],
  );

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

  const detachAudioRoomControl = useCallback((): void => {
    unregisterAudioRoomRef.current?.();
    unregisterAudioRoomRef.current = null;
  }, []);

  // ---- screen share state (single sharer; smallest identity wins races) ----

  const clearScreenShareState = useCallback((): void => {
    localSharingRef.current = false;
    remoteScreenSharingRef.current = false;
    screenShareStartingRef.current = false;
    raceRevokeRef.current = false;
    screenShareOpRef.current += 1;
    sharingScreenIdsRef.current = new Set<string>();
    if (mountedRef.current) {
      setLocalSharingScreen(false);
      setLocalScreenTrack(null);
      setRemoteScreenSharing(false);
      setRemoteScreenTrack(null);
      setRemoteScreenSharerName(null);
      setRemoteScreenSharerIdentity(null);
      setSharingScreenIds(sharingScreenIdsRef.current);
      setScreenShareStarting(false);
    }
  }, []);

  const resolveParticipantName = useCallback((participant: Participant): string => {
    const known = knownUsersRef.current[participant.identity]?.display_name;
    const trimmed = participant.name?.trim();
    if (known) return known;
    if (trimmed) return trimmed;
    return `Member ${shortIdentity(participant.identity)}`;
  }, []);

  const revokeRaceRef = useRef<(room: Room) => void>(() => undefined);

  const refreshScreenShareState = useCallback(
    (room: Room, skipRaceCheck = false): void => {
      if (roomRef.current !== room) return;
      const localShare = getLocalScreenShare(room);
      const localSharingNow = localShare !== null;
      const localTrack = localShare?.track ?? null;
      const remoteShares = listRemoteScreenShares(room.remoteParticipants.values());
      const winner = remoteShares[0] ?? null;
      const remoteSharingNow = winner !== null;
      const remoteTrack = winner?.track ?? null;
      const remoteName = winner ? resolveParticipantName(winner.participant) : null;
      const remoteIdentity = winner?.identity ?? null;

      const ids = new Set<string>();
      if (localSharingNow) ids.add(room.localParticipant.identity);
      for (const share of remoteShares) ids.add(share.identity);
      const idsChanged = !sameIdentitySet(sharingScreenIdsRef.current, ids);
      if (idsChanged) sharingScreenIdsRef.current = ids;

      localSharingRef.current = localSharingNow;
      remoteScreenSharingRef.current = remoteSharingNow;
      if (mountedRef.current) {
        setLocalSharingScreen((previous) => (previous === localSharingNow ? previous : localSharingNow));
        setLocalScreenTrack((previous) => (previous === localTrack ? previous : localTrack));
        setRemoteScreenSharing((previous) => (previous === remoteSharingNow ? previous : remoteSharingNow));
        setRemoteScreenTrack((previous) => (previous === remoteTrack ? previous : remoteTrack));
        setRemoteScreenSharerName((previous) => (previous === remoteName ? previous : remoteName));
        setRemoteScreenSharerIdentity((previous) => (previous === remoteIdentity ? previous : remoteIdentity));
        if (idsChanged) setSharingScreenIds(sharingScreenIdsRef.current);
      }

      if (
        !skipRaceCheck &&
        localSharingNow &&
        winner &&
        !localWinsScreenShareRace(room.localParticipant.identity, winner.identity)
      ) {
        revokeRaceRef.current(room);
      }
    },
    [resolveParticipantName],
  );

  const revokeScreenShareForRace = useCallback(
    (room: Room): void => {
      if (raceRevokeRef.current) return;
      raceRevokeRef.current = true;
      void (async () => {
        try {
          await room.localParticipant.setScreenShareEnabled(false);
        } catch {
          /* best-effort stop; refresh below reflects reality */
        } finally {
          raceRevokeRef.current = false;
        }
        if (roomRef.current !== room || !mountedRef.current) return;
        refreshScreenShareState(room, true);
        syncRoomParticipants(room);
        pushToastRef.current('info', 'Someone else is already sharing.');
      })();
    },
    [refreshScreenShareState, syncRoomParticipants],
  );
  revokeRaceRef.current = revokeScreenShareForRace;

  const stopActiveConnection = useCallback((): void => {
    detachAudioRoomControl();
    abortRef.current?.abort();
    abortRef.current = null;
    const room = roomRef.current;
    roomRef.current = null;
    clearAudioElements();
    clearScreenShareState();
    if (room) disposeRoom(room, true);
    if (mountedRef.current) {
      setLiveParticipants([]);
      setActiveSpeakerIds(new Set());
    }
  }, [clearAudioElements, clearScreenShareState, detachAudioRoomControl, disposeRoom]);

  const resetMediaFlags = useCallback((): void => {
    previousMutedRef.current = false;
    commitMuted(false);
    commitDeafened(false);
  }, [commitDeafened, commitMuted]);

  /** Intentional teardown back to idle (Leave, forced removal, error dismiss). */
  const forceDisconnect = useCallback(
    (options: { toast?: string; silent?: boolean } = {}): void => {
      const activeTarget = targetRef.current;
      if (statusRef.current === 'idle' && !activeTarget) return;
      opSeqRef.current += 1;
      stopActiveConnection();
      commitStatus('idle');
      commitTarget(null);
      if (mountedRef.current) setError(null);
      resetMediaFlags();
      if (!options.silent && options.toast) pushToastRef.current('info', options.toast);
    },
    [commitStatus, commitTarget, resetMediaFlags, stopActiveConnection],
  );

  const leave = useCallback(
    (options?: { silent?: boolean }): void => {
      const activeTarget = targetRef.current;
      if (statusRef.current === 'idle' && !activeTarget) return;
      const shouldPlayLeave =
        !options?.silent && (statusRef.current === 'connected' || statusRef.current === 'reconnecting');
      forceDisconnect({
        toast: activeTarget && statusRef.current !== 'error' ? `Left ${activeTarget.channelName}.` : undefined,
        silent: options?.silent,
      });
      if (shouldPlayLeave) playSound('voice.leave');
    },
    [forceDisconnect],
  );

  const dismissError = useCallback((): void => {
    if (statusRef.current !== 'error') return;
    opSeqRef.current += 1;
    stopActiveConnection();
    commitStatus('idle');
    commitTarget(null);
    if (mountedRef.current) setError(null);
    resetMediaFlags();
  }, [commitStatus, commitTarget, resetMediaFlags, stopActiveConnection]);

  // ---- LiveKit room listeners (bound before connect) ----

  const attachRoomListeners = useCallback(
    (room: Room, seq: number): void => {
      const stillCurrent = (): boolean => roomRef.current === room && opSeqRef.current === seq;
      // Publication maps can settle just after an event; reconcile now and next tick.
      const refreshScreenSoon = (): void => {
        if (!stillCurrent()) return;
        refreshScreenShareState(room);
        window.setTimeout(() => {
          if (roomRef.current === room) refreshScreenShareState(room);
        }, 0);
      };

      room.on(RoomEvent.ParticipantConnected, (participant) => {
        if (!stillCurrent()) return;
        if (participant.identity !== user.id && statusRef.current === 'connected') {
          playSound('voice.participant.join');
        }
        syncRoomParticipants(room);
        refreshScreenSoon();
      });
      room.on(RoomEvent.ParticipantDisconnected, (participant) => {
        if (!stillCurrent()) return;
        detachAudioForIdentity(participant.identity);
        if (participant.identity !== user.id && statusRef.current === 'connected') {
          playSound('voice.participant.leave');
        }
        syncRoomParticipants(room);
        refreshScreenSoon();
      });
      room.on(RoomEvent.TrackSubscribed, (track, publication, participant) => {
        if (!stillCurrent()) return;
        if (track.kind === Track.Kind.Audio && !isScreenShareAudio(publication, track)) {
          attachRemoteAudio(room, track, publication.trackSid ?? track.sid ?? '', participant.identity);
        }
        syncRoomParticipants(room);
        refreshScreenShareState(room);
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
          window.setTimeout(() => {
            if (roomRef.current === room) refreshScreenShareState(room);
          }, 0);
        } else {
          refreshScreenShareState(room);
        }
        syncRoomParticipants(room);
      });
      room.on(RoomEvent.TrackPublished, () => {
        if (!stillCurrent()) return;
        syncRoomParticipants(room);
        refreshScreenSoon();
      });
      room.on(RoomEvent.TrackUnpublished, () => {
        if (!stillCurrent()) return;
        syncRoomParticipants(room);
        refreshScreenSoon();
      });
      room.on(RoomEvent.TrackMuted, () => {
        if (!stillCurrent()) return;
        syncRoomParticipants(room);
        refreshScreenShareState(room);
      });
      room.on(RoomEvent.TrackUnmuted, () => {
        if (!stillCurrent()) return;
        syncRoomParticipants(room);
        refreshScreenShareState(room);
      });
      room.on(RoomEvent.LocalTrackPublished, () => {
        if (!stillCurrent()) return;
        syncRoomParticipants(room);
        refreshScreenSoon();
      });
      room.on(RoomEvent.LocalTrackUnpublished, () => {
        if (!stillCurrent()) return;
        syncRoomParticipants(room);
        refreshScreenSoon();
      });
      room.on(RoomEvent.ActiveSpeakersChanged, (speakers) => {
        if (!stillCurrent() || !mountedRef.current) return;
        setActiveSpeakerIds(new Set(speakers.map((speaker) => speaker.identity)));
      });
      room.on(RoomEvent.Reconnecting, () => {
        if (!stillCurrent()) return;
        if (statusRef.current === 'connected') {
          commitStatus('reconnecting');
          setActiveSpeakerIds(new Set());
        }
      });
      room.on(RoomEvent.Reconnected, () => {
        if (!stillCurrent()) return;
        if (statusRef.current === 'reconnecting') {
          commitStatus('connected');
          syncRoomParticipants(room);
          refreshScreenShareState(room);
        }
      });
      room.on(RoomEvent.ConnectionStateChanged, (state) => {
        if (!stillCurrent()) return;
        if (state === ConnectionState.Reconnecting && statusRef.current === 'connected') {
          commitStatus('reconnecting');
          setActiveSpeakerIds(new Set());
        } else if (state === ConnectionState.Connected && statusRef.current === 'reconnecting') {
          commitStatus('connected');
          syncRoomParticipants(room);
          refreshScreenShareState(room);
        }
      });
      room.on(RoomEvent.Disconnected, () => {
        if (roomRef.current !== room) return; // intentional teardown already detached
        roomRef.current = null;
        detachAudioRoomControl();
        clearAudioElements();
        clearScreenShareState();
        disposeRoom(room, false);
        if (!mountedRef.current) return;
        setActiveSpeakerIds(new Set());
        setLiveParticipants([]);
        resetMediaFlags();
        if (!targetRef.current) {
          commitStatus('idle');
          return;
        }
        setError(describeVoiceDisconnectedError());
        commitStatus('error');
      });
    },
    [
      attachRemoteAudio,
      clearAudioElements,
      clearScreenShareState,
      commitStatus,
      detachAudioForIdentity,
      detachAudioRoomControl,
      detachRemoteAudio,
      disposeRoom,
      refreshScreenShareState,
      resetMediaFlags,
      syncRoomParticipants,
      user.id,
    ],
  );

  // ---- join / switch ----

  const join = useCallback(
    async (
      channel: { id: string; name: string },
      community: { id: string; name: string },
    ): Promise<void> => {
      if (cooldownUntilRef.current !== null && Date.now() < cooldownUntilRef.current) return;
      const currentStatus = statusRef.current;
      const currentTarget = targetRef.current;
      if (currentTarget?.channelId === channel.id && (currentStatus === 'connected' || currentStatus === 'joining')) {
        return;
      }
      const switching =
        currentTarget !== null &&
        currentTarget.channelId !== channel.id &&
        (currentStatus === 'connected' || currentStatus === 'reconnecting');

      const nextTarget: VoiceTarget = {
        channelId: channel.id,
        channelName: channel.name,
        communityId: community.id,
        communityName: community.name,
      };
      const seq = ++opSeqRef.current;
      stopActiveConnection();
      commitTarget(nextTarget);
      commitStatus('joining');
      if (mountedRef.current) setError(null);
      resetMediaFlags();
      setLiveParticipants([]);
      setActiveSpeakerIds(new Set());

      const controller = new AbortController();
      abortRef.current = controller;
      const isStale = (): boolean => opSeqRef.current !== seq || controller.signal.aborted;

      let room: Room | null = null;
      try {
        let joinInfo;
        try {
          joinInfo = await joinVoiceChannel(channel.id, controller.signal);
        } catch (err) {
          if (isStale() || isAbortLike(err)) return;
          if (isSessionExpiredError(err)) {
            if (opSeqRef.current === seq) {
              commitStatus('idle');
              commitTarget(null);
            }
            return;
          }
          const copy = describeVoiceJoinError(err);
          if (opSeqRef.current !== seq || !mountedRef.current) return;
          if (copy.cooldownSecs !== null && copy.cooldownSecs > 0) {
            setCooldown(Date.now() + copy.cooldownSecs * 1000);
          }
          setError(copy);
          commitStatus('error');
          return;
        }
        if (isStale()) return;

        room = new Room(buildAudioRoomOptions());
        roomRef.current = room;
        unregisterAudioRoomRef.current?.();
        unregisterAudioRoomRef.current = registerActiveAudioRoom(room);
        attachRoomListeners(room, seq);
        try {
          await room.connect(joinInfo.url, joinInfo.token);
        } catch (err) {
          if (roomRef.current === room) {
            roomRef.current = null;
            detachAudioRoomControl();
            clearAudioElements();
            disposeRoom(room, true);
          }
          room = null;
          if (isStale() || isAbortLike(err)) return;
          if (isSessionExpiredError(err)) {
            if (opSeqRef.current === seq) {
              commitStatus('idle');
              commitTarget(null);
            }
            return;
          }
          if (!mountedRef.current) return;
          if (opSeqRef.current === seq && statusRef.current === 'error') return;
          setError(describeVoiceConnectError(err));
          commitStatus('error');
          return;
        }
        if (isStale()) {
          if (roomRef.current === room) {
            roomRef.current = null;
            detachAudioRoomControl();
            clearAudioElements();
            disposeRoom(room, true);
          }
          return;
        }
        if (roomRef.current !== room) return; // unexpected disconnect already surfaced

        // Unlock remote audio playback while still inside the user gesture flow.
        void room.startAudio().catch(() => undefined);

        // Explicit consent: the microphone is enabled only here, after the click
        // that started join() and after the LiveKit room connection succeeded.
        try {
          await room.localParticipant.setMicrophoneEnabled(true);
        } catch (err) {
          if (roomRef.current === room) {
            roomRef.current = null;
            detachAudioRoomControl();
            clearAudioElements();
            disposeRoom(room, true);
          }
          room = null;
          if (isStale() || isAbortLike(err)) return;
          if (isSessionExpiredError(err)) {
            if (opSeqRef.current === seq) {
              commitStatus('idle');
              commitTarget(null);
            }
            return;
          }
          if (!mountedRef.current) return;
          if (opSeqRef.current === seq && statusRef.current === 'error') return;
          setError(describeVoiceMicError(err));
          commitStatus('error');
          return;
        }
        if (isStale()) {
          if (roomRef.current === room) {
            roomRef.current = null;
            detachAudioRoomControl();
            clearAudioElements();
            disposeRoom(room, true);
          }
          return;
        }
        if (roomRef.current !== room) return; // unexpected disconnect already surfaced
        if (!mountedRef.current) {
          if (roomRef.current === room) {
            roomRef.current = null;
            detachAudioRoomControl();
            disposeRoom(room, true);
          }
          return;
        }

        commitMuted(false);
        commitDeafened(false);
        commitStatus('connected');
        syncRoomParticipants(room);
        refreshScreenShareState(room);
        playSound('voice.join');
        if (switching) pushToastRef.current('info', `Switched to ${channel.name}.`);
      } catch (err) {
        if (isStale() || isAbortLike(err)) return;
        if (isSessionExpiredError(err)) {
          if (opSeqRef.current === seq) {
            commitStatus('idle');
            commitTarget(null);
          }
          return;
        }
        if (room) {
          if (roomRef.current === room) {
            roomRef.current = null;
            detachAudioRoomControl();
            clearAudioElements();
            disposeRoom(room, true);
          }
        }
        if (!mountedRef.current) return;
        setError(describeVoiceConnectError(err));
        commitStatus('error');
      } finally {
        if (abortRef.current === controller) abortRef.current = null;
      }
    },
    [
      attachRoomListeners,
      clearAudioElements,
      commitDeafened,
      commitMuted,
      commitStatus,
      commitTarget,
      detachAudioRoomControl,
      disposeRoom,
      resetMediaFlags,
      refreshScreenShareState,
      setCooldown,
      syncRoomParticipants,
    ],
  );

  const retry = useCallback((): void => {
    const current = targetRef.current;
    if (!current) return;
    if (cooldownUntilRef.current !== null && Date.now() < cooldownUntilRef.current) return;
    void join(
      { id: current.channelId, name: current.channelName },
      { id: current.communityId, name: current.communityName },
    );
  }, [join]);

  // ---- mute / deafen ----

  const toggleMute = useCallback((): void => {
    const room = roomRef.current;
    if (!room || statusRef.current !== 'connected' || deafenedRef.current) return;
    const nextMuted = !mutedRef.current;
    void (async () => {
      try {
        await room.localParticipant.setMicrophoneEnabled(!nextMuted);
        if (roomRef.current !== room) return;
        commitMuted(nextMuted);
        syncRoomParticipants(room);
        playSound('ui.toggle');
      } catch (err) {
        if (roomRef.current !== room) return;
        if (isSessionExpiredError(err)) return;
        pushToastRef.current('error', "Couldn't change your microphone. Try again.");
      }
    })();
  }, [commitMuted, syncRoomParticipants]);

  const toggleDeafen = useCallback((): void => {
    const room = roomRef.current;
    if (!room || statusRef.current !== 'connected') return;
    const nextDeafened = !deafenedRef.current;
    void (async () => {
      if (nextDeafened) {
        const wasMuted = mutedRef.current;
        previousMutedRef.current = wasMuted;
        commitDeafened(true);
        commitMuted(true);
        applyDeafenToAudio(true);
        try {
          await room.localParticipant.setMicrophoneEnabled(false);
          if (roomRef.current !== room) return;
          syncRoomParticipants(room);
          playSound('ui.toggle');
        } catch (err) {
          if (roomRef.current !== room) return;
          if (isSessionExpiredError(err)) return;
          // Keep state truthful: if the mic could not be muted, do not claim deafened.
          commitDeafened(false);
          commitMuted(wasMuted);
          previousMutedRef.current = wasMuted;
          applyDeafenToAudio(false);
          syncRoomParticipants(room);
          pushToastRef.current('error', "Couldn't mute your microphone. Try again.");
        }
        return;
      }

      // Undeafen: restore remote audio and the microphone state from before.
      const restoreMic = !previousMutedRef.current;
      commitDeafened(false);
      applyDeafenToAudio(false);
      if (!restoreMic) {
        commitMuted(true);
        syncRoomParticipants(room);
        playSound('ui.toggle');
        return;
      }
      commitMuted(false);
      syncRoomParticipants(room);
      try {
        await room.localParticipant.setMicrophoneEnabled(true);
        if (roomRef.current !== room) return;
        syncRoomParticipants(room);
        playSound('ui.toggle');
      } catch (err) {
        if (roomRef.current !== room) return;
        if (isSessionExpiredError(err)) return;
        commitMuted(true);
        syncRoomParticipants(room);
        pushToastRef.current('error', "Couldn't turn your microphone back on. Allow microphone access and try again.");
      }
    })();
  }, [applyDeafenToAudio, commitDeafened, commitMuted, syncRoomParticipants]);

  // ---- screen share (explicit user gesture only; video-only capture) ----

  const startScreenShare = useCallback((): void => {
    const room = roomRef.current;
    if (!room || statusRef.current !== 'connected') return;
    if (!isScreenShareSupported()) return;
    if (screenShareStartingRef.current || localSharingRef.current || remoteScreenSharingRef.current) return;
    screenShareStartingRef.current = true;
    const op = ++screenShareOpRef.current;
    if (mountedRef.current) setScreenShareStarting(true);
    // Called synchronously inside the click gesture so getDisplayMedia keeps
    // its user activation.
    void (async () => {
      try {
        await room.localParticipant.setScreenShareEnabled(true, SCREEN_SHARE_CAPTURE_OPTIONS);
        if (roomRef.current !== room) {
          stopLocalScreenShareBestEffort(room);
          return;
        }
        refreshScreenShareState(room);
        syncRoomParticipants(room);
      } catch (err) {
        if (roomRef.current !== room || isSessionExpiredError(err)) return;
        if (isScreenShareCancelError(err)) return;
        pushToastRef.current('error', "Couldn't share your screen. Try again.");
        refreshScreenShareState(room);
      } finally {
        if (op === screenShareOpRef.current) {
          screenShareStartingRef.current = false;
          if (mountedRef.current) setScreenShareStarting(false);
        }
      }
    })();
  }, [refreshScreenShareState, syncRoomParticipants]);

  const stopScreenShare = useCallback((): void => {
    const room = roomRef.current;
    if (!room || !localSharingRef.current) return;
    if (statusRef.current !== 'connected' && statusRef.current !== 'reconnecting') return;
    screenShareOpRef.current += 1;
    screenShareStartingRef.current = false;
    if (mountedRef.current) setScreenShareStarting(false);
    void (async () => {
      try {
        await room.localParticipant.setScreenShareEnabled(false);
      } catch {
        /* best-effort stop; refresh below reflects reality */
      }
      if (roomRef.current === room && mountedRef.current) {
        refreshScreenShareState(room);
        syncRoomParticipants(room);
      }
    })();
  }, [refreshScreenShareState, syncRoomParticipants]);

  // ---- realtime events: force disconnect on deleted channels/communities ----

  useEffect(() => {
    return subscribe((event) => {
      if (event.type === 'channel.deleted') {
        if (targetRef.current?.channelId === event.id) {
          forceDisconnect({ toast: 'This voice channel is no longer available.' });
        }
      } else if (event.type === 'community.deleted') {
        if (targetRef.current?.communityId === event.communityId) forceDisconnect();
      } else if (event.type === 'community.member.removed') {
        if (event.userId === user.id && targetRef.current?.communityId === event.communityId) {
          forceDisconnect();
        }
      } else if (event.type === 'ready') {
        const current = targetRef.current;
        if (
          current &&
          !event.snapshot.communities.some((entry) => entry.channels.some((ch) => ch.id === current.channelId))
        ) {
          forceDisconnect({ toast: 'This voice channel is no longer available.' });
        }
      }
    });
  }, [forceDisconnect, subscribe, user.id]);

  // ---- unmount: release everything (logout / session expiry / workspace unmount) ----

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      opSeqRef.current += 1;
      abortRef.current?.abort();
      abortRef.current = null;
      const room = roomRef.current;
      roomRef.current = null;
      detachAudioRoomControl();
      clearAudioElements();
      clearScreenShareState();
      if (room) disposeRoom(room, true);
    };
  }, [clearAudioElements, clearScreenShareState, detachAudioRoomControl, disposeRoom]);

  // ---- cooldown countdown ----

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

  // ---- identity → PublicUser cache (self, friends, then fetched on demand) ----

  useEffect(() => {
    setKnownUsers((previous) => {
      let changed = false;
      const next = { ...previous };
      const add = (person: PublicUser): void => {
        const existing = next[person.id];
        if (
          !existing ||
          existing.display_name !== person.display_name ||
          existing.username !== person.username ||
          existing.avatar_url !== person.avatar_url
        ) {
          next[person.id] = person;
          changed = true;
        }
      };
      add(user);
      for (const friend of friends) add(friend);
      return changed ? next : previous;
    });
  }, [user, friends]);

  useEffect(() => {
    const ids = new Set<string>();
    for (const participant of liveParticipants) {
      if (looksLikeUuid(participant.identity)) ids.add(participant.identity);
    }
    for (const list of Object.values(voiceStates)) {
      for (const participant of list as VoiceParticipant[]) {
        const id = participant.user_id ?? (looksLikeUuid(participant.identity) ? participant.identity : null);
        if (id) ids.add(id);
      }
    }
    for (const id of ids) {
      if (id === user.id || knownUsersRef.current[id] || attemptedUserFetchRef.current.has(id)) continue;
      attemptedUserFetchRef.current.add(id);
      void authedRequest<unknown>(`/v1/users/${encodeURIComponent(id)}`).then(
        (payload) => {
          if (!mountedRef.current) return;
          try {
            const parsed = parseUserEnvelope(payload);
            setKnownUsers((previous) => ({ ...previous, [parsed.id]: parsed }));
          } catch {
            /* best-effort cache; fall back to LiveKit/server name */
          }
        },
        (error: unknown) => {
          if (isSessionExpiredError(error)) return;
          /* 404/network: keep the fallback name */
        },
      );
    }
  }, [liveParticipants, voiceStates, user.id]);

  // Refresh the sharer's display name if the identity cache resolves while a
  // remote screen share is already on stage.
  useEffect(() => {
    const room = roomRef.current;
    if (!room || (!localSharingRef.current && !remoteScreenSharingRef.current)) return;
    refreshScreenShareState(room);
  }, [knownUsers, refreshScreenShareState]);

  // ---- derived roster + counts ----

  const getRoster = useCallback(
    (channelId: string): VoiceRosterMember[] => {
      const useLive =
        target?.channelId === channelId &&
        (status === 'connected' || status === 'reconnecting' || status === 'joining');
      return buildVoiceRoster({
        channelId,
        liveChannelId: useLive ? channelId : null,
        liveParticipants: useLive ? liveParticipants : [],
        serverParticipants: voiceStates[channelId] ?? [],
        speakingIds: useLive ? activeSpeakerIds : new Set<string>(),
        sharingScreenIds: useLive ? sharingScreenIds : new Set<string>(),
        viewerId: user.id,
        viewerMuted: muted,
        viewerDeafened: deafened,
        usersById: knownUsers,
      });
    },
    [target, status, liveParticipants, activeSpeakerIds, sharingScreenIds, voiceStates, user.id, muted, deafened, knownUsers],
  );

  const cooldownRemaining =
    cooldownUntil === null ? 0 : Math.max(0, Math.ceil((cooldownUntil - clockNow) / 1000));

  return {
    status,
    target,
    error,
    muted,
    deafened,
    cooldownRemaining,
    isVoiceActive: status !== 'idle' && target !== null,
    screenShareSupported: isScreenShareSupported(),
    localSharingScreen,
    remoteScreenSharing,
    localScreenTrack,
    remoteScreenTrack,
    remoteScreenSharerName,
    remoteScreenSharerIdentity,
    screenShareStarting,
    startScreenShare,
    stopScreenShare,
    join,
    leave,
    retry,
    dismissError,
    toggleMute,
    toggleDeafen,
    getRoster,
    participantCountFor: (channelId: string) => getRoster(channelId).length,
    hasSpeakingFor: (channelId: string) => getRoster(channelId).some((member) => member.isSpeaking),
  };
}
