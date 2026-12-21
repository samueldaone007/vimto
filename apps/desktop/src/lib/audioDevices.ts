// Audio device preferences + room switching (in-memory for the page session).
//
// - Microphone + speaker preferences live only in module memory (null = system
//   default); nothing is written to web storage. Reload resets to defaults.
// - Device names are hidden by browsers until microphone permission is granted;
//   `requestDeviceLabels()` is only invoked from an explicit user button and
//   always stops the temporary stream tracks immediately.
// - Room options are built synchronously from the latest enumeration:
//     audioCaptureDefaults.deviceId (selected mic)
//     audioOutput.deviceId        (selected speaker, only when supported)
//   LiveKit's LocalParticipant.createTracks() merges audioCaptureDefaults into
//   setMicrophoneEnabled(true); Room's constructor/remote participant setup
//   applies audioOutput to attached remote audio elements via setSinkId.
// - Active rooms register here; selecting a device applies
//   room.switchActiveDevice('audioinput'|'audiooutput', deviceId) to every
//   registered room. LiveKit updates the capture defaults + current mic track
//   for audioinput, and calls setSinkId on all remote audio elements (present
//   and future) for audiooutput. Failures keep the previous preference and
//   surface an inline error without tearing down the room.

import { useEffect, useSyncExternalStore } from 'react';
import { supportsAudioOutputSelection, type Room, type RoomOptions } from 'livekit-client';

export interface AudioDeviceInfo {
  deviceId: string;
  label: string;
}

export interface AudioDevicesSnapshot {
  microphones: AudioDeviceInfo[];
  speakers: AudioDeviceInfo[];
  micDeviceId: string | null;
  speakerDeviceId: string | null;
  supportsMicrophoneSelection: boolean;
  supportsSpeakerSelection: boolean;
  labelsAvailable: boolean;
  loaded: boolean;
  busy: boolean;
  error: string | null;
  /** True when enumeration returned no microphone entries at all. */
  noMicrophones: boolean;
  /** True when enumeration returned no speaker entries at all. */
  noSpeakers: boolean;
}

export interface AudioDevicesController extends AudioDevicesSnapshot {
  chooseMic: (deviceId: string | null) => Promise<void>;
  chooseSpeaker: (deviceId: string | null) => Promise<void>;
  requestDeviceLabels: () => Promise<void>;
  refresh: () => Promise<void>;
}

interface RawAudioDevice {
  kind: 'audioinput' | 'audiooutput';
  deviceId: string;
  label: string;
}

interface MediaDevicesLike {
  enumerateDevices?: () => Promise<Array<Partial<MediaDeviceInfo>>>;
  getUserMedia?: (constraints: MediaStreamConstraints) => Promise<MediaStream>;
  addEventListener?: (type: string, listener: () => void) => void;
  removeEventListener?: (type: string, listener: () => void) => void;
}

const INITIAL_SNAPSHOT: AudioDevicesSnapshot = {
  microphones: [],
  speakers: [],
  micDeviceId: null,
  speakerDeviceId: null,
  supportsMicrophoneSelection: false,
  supportsSpeakerSelection: false,
  labelsAvailable: false,
  loaded: false,
  busy: false,
  error: null,
  noMicrophones: false,
  noSpeakers: false,
};

let state: AudioDevicesSnapshot = INITIAL_SNAPSHOT;
let rawAudioDevices: RawAudioDevice[] = [];
let snapshotVersion = 0;
const listeners = new Set<() => void>();
const activeRooms = new Set<Room>();

let refreshInFlight: Promise<void> | null = null;
let refreshQueued = false;
let enumerateSequence = 0;

let deviceChangeBound = false;
let deviceChangeTarget: MediaDevicesLike | null = null;
let deviceChangeHandler: (() => void) | null = null;

function emit(): void {
  snapshotVersion += 1;
  for (const listener of Array.from(listeners)) {
    try {
      listener();
    } catch {
      /* keep other subscribers alive */
    }
  }
}

function publish(patch: Partial<AudioDevicesSnapshot>): void {
  state = { ...state, ...patch };
  emit();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function getSnapshot(): AudioDevicesSnapshot {
  return state;
}

function getServerSnapshot(): AudioDevicesSnapshot {
  return INITIAL_SNAPSHOT;
}

/** Read current snapshot outside React (diagnostics/tests). */
export function getAudioDevicesSnapshot(): AudioDevicesSnapshot {
  initializeState();
  return state;
}

function mediaDevices(): MediaDevicesLike | null {
  if (typeof navigator === 'undefined') return null;
  try {
    return (navigator.mediaDevices as unknown as MediaDevicesLike | undefined) ?? null;
  } catch {
    return null;
  }
}

function outputSelectionSupported(): boolean {
  try {
    return supportsAudioOutputSelection();
  } catch {
    return false;
  }
}

function computeSupport(): { mic: boolean; speaker: boolean } {
  const md = mediaDevices();
  const canEnumerate = Boolean(md && typeof md.enumerateDevices === 'function');
  const mic = canEnumerate && typeof md?.getUserMedia === 'function';
  const speaker = canEnumerate && outputSelectionSupported();
  return { mic, speaker };
}

/** Initialize synchronous support flags once (lazy; callable from any entry). */
function initializeState(): void {
  if (typeof navigator === 'undefined') return;
  const support = computeSupport();
  if (
    !state.loaded &&
    state.microphones.length === 0 &&
    (state.supportsMicrophoneSelection !== support.mic || state.supportsSpeakerSelection !== support.speaker)
  ) {
    state = { ...state, supportsMicrophoneSelection: support.mic, supportsSpeakerSelection: support.speaker };
  }
}

function ensureDeviceChangeListener(): void {
  const md = mediaDevices();
  if (deviceChangeBound && deviceChangeTarget === md) return;
  if (deviceChangeBound && deviceChangeTarget && deviceChangeHandler) {
    try {
      deviceChangeTarget.removeEventListener?.('devicechange', deviceChangeHandler);
    } catch {
      /* ignore */
    }
  }
  deviceChangeBound = false;
  deviceChangeTarget = null;
  deviceChangeHandler = null;
  if (!md || typeof md.addEventListener !== 'function') return;

  const handler = (): void => {
    void refreshAudioDevices();
  };
  try {
    md.addEventListener('devicechange', handler);
    deviceChangeBound = true;
    deviceChangeTarget = md;
    deviceChangeHandler = handler;
  } catch {
    /* ignore */
  }
}

function isSelectableId(deviceId: string): boolean {
  return deviceId.length > 0 && deviceId !== 'default' && deviceId !== 'communications';
}

function deviceLabel(label: string, prefix: 'Microphone' | 'Speaker', index: number): string {
  const trimmed = label.trim();
  return trimmed.length > 0 ? trimmed : `${prefix} ${index + 1}`;
}

function reconcilePreferences(
  microphones: AudioDeviceInfo[],
  speakers: AudioDeviceInfo[],
  supportsMic: boolean,
  supportsSpeaker: boolean,
): { micDeviceId: string | null; speakerDeviceId: string | null } {
  let micDeviceId = state.micDeviceId;
  if (micDeviceId !== null && (!supportsMic || !microphones.some((device) => device.deviceId === micDeviceId))) {
    micDeviceId = null;
  }
  let speakerDeviceId = state.speakerDeviceId;
  if (
    speakerDeviceId !== null &&
    (!supportsSpeaker || !speakers.some((device) => device.deviceId === speakerDeviceId))
  ) {
    speakerDeviceId = null;
  }
  return { micDeviceId, speakerDeviceId };
}

async function enumerateAudioDevices(): Promise<void> {
  const seq = ++enumerateSequence;
  const md = mediaDevices();
  const support = computeSupport();

  if (!md || typeof md.enumerateDevices !== 'function') {
    rawAudioDevices = [];
    publish({
      microphones: [],
      speakers: [],
      supportsMicrophoneSelection: false,
      supportsSpeakerSelection: false,
      labelsAvailable: false,
      loaded: true,
      micDeviceId: null,
      speakerDeviceId: null,
      noMicrophones: true,
      noSpeakers: true,
    });
    return;
  }

  let raw: Array<Partial<MediaDeviceInfo>> = [];
  try {
    raw = (await md.enumerateDevices()) ?? [];
  } catch (error) {
    if (seq !== enumerateSequence) return;
    console.debug('[vimto] could not enumerate audio devices', error);
    rawAudioDevices = [];
    publish({
      microphones: [],
      speakers: [],
      supportsMicrophoneSelection: support.mic,
      supportsSpeakerSelection: support.speaker,
      labelsAvailable: false,
      loaded: true,
      noMicrophones: false,
      noSpeakers: false,
    });
    return;
  }
  if (seq !== enumerateSequence) return;

  const audioEntries = Array.isArray(raw)
    ? raw.filter(
        (entry): entry is Partial<MediaDeviceInfo> =>
          Boolean(entry) && (entry.kind === 'audioinput' || entry.kind === 'audiooutput'),
      )
    : [];
  rawAudioDevices = audioEntries.map((entry) => ({
    kind: entry.kind === 'audiooutput' ? 'audiooutput' : 'audioinput',
    deviceId: typeof entry.deviceId === 'string' ? entry.deviceId : '',
    label: typeof entry.label === 'string' ? entry.label : '',
  }));

  const rawMicrophones = rawAudioDevices.filter((device) => device.kind === 'audioinput');
  const rawSpeakers = rawAudioDevices.filter((device) => device.kind === 'audiooutput');

  const microphones: AudioDeviceInfo[] = support.mic
    ? rawMicrophones
        .filter((device) => isSelectableId(device.deviceId))
        .map((device, index) => ({
          deviceId: device.deviceId,
          label: deviceLabel(device.label, 'Microphone', index),
        }))
    : [];
  const speakers: AudioDeviceInfo[] = support.speaker
    ? rawSpeakers
        .filter((device) => isSelectableId(device.deviceId))
        .map((device, index) => ({
          deviceId: device.deviceId,
          label: deviceLabel(device.label, 'Speaker', index),
        }))
    : [];

  const labelsAvailable = rawAudioDevices.some((device) => device.label.trim().length > 0);
  const prefs = reconcilePreferences(microphones, speakers, support.mic, support.speaker);

  publish({
    microphones,
    speakers,
    micDeviceId: prefs.micDeviceId,
    speakerDeviceId: prefs.speakerDeviceId,
    supportsMicrophoneSelection: support.mic,
    supportsSpeakerSelection: support.speaker,
    labelsAvailable,
    loaded: true,
    noMicrophones: rawMicrophones.length === 0,
    noSpeakers: rawSpeakers.length === 0,
  });
}

/** Refresh device lists (and clear vanished preferences). Coalesced; never throws. */
export function refreshAudioDevices(): Promise<void> {
  initializeState();
  ensureDeviceChangeListener();
  if (refreshInFlight) {
    refreshQueued = true;
    return refreshInFlight;
  }
  const task = enumerateAudioDevices()
    .catch((error) => {
      console.debug('[vimto] audio device refresh failed', error);
    })
    .finally(() => {
      if (refreshInFlight === task) refreshInFlight = null;
      if (refreshQueued) {
        refreshQueued = false;
        void refreshAudioDevices();
      }
    });
  refreshInFlight = task;
  return task;
}

/**
 * Resolve a LiveKit switchActiveDevice id for "system default" (preference
 * null): prefer an enumerated synthetic `default` entry; then a device labelled
 * Default; then the first selectable device of that kind; finally 'default'.
 */
function resolveSwitchDeviceId(kind: 'audioinput' | 'audiooutput', preferred: string | null): string {
  if (preferred !== null) return preferred;
  const rawKind = rawAudioDevices.filter((device) => device.kind === kind);
  const syntheticDefault = rawKind.find((device) => device.deviceId === 'default');
  if (syntheticDefault) return 'default';
  const labelledDefault = rawKind.find(
    (device) => isSelectableId(device.deviceId) && /^default\b/i.test(device.label.trim()),
  );
  if (labelledDefault) return labelledDefault.deviceId;
  const firstSelectable = (kind === 'audioinput' ? state.microphones : state.speakers)[0];
  if (firstSelectable) return firstSelectable.deviceId;
  return 'default';
}

async function switchRegisteredRooms(
  kind: 'audioinput' | 'audiooutput',
  deviceId: string,
): Promise<boolean> {
  const rooms = Array.from(activeRooms);
  if (rooms.length === 0) return true;
  try {
    const results = await Promise.all(
      rooms.map(async (room) => {
        const ok = await room.switchActiveDevice(kind, deviceId);
        return ok !== false;
      }),
    );
    return results.every(Boolean);
  } catch (error) {
    console.debug('[vimto] audio device switch failed', error);
    return false;
  }
}

/** Save a microphone preference and switch any active room live. */
export async function chooseMic(deviceId: string | null): Promise<void> {
  if (state.busy) return;
  if (!state.supportsMicrophoneSelection) {
    publish({ error: "Microphone choice isn't available on this browser." });
    return;
  }
  if (deviceId !== null && !state.microphones.some((device) => device.deviceId === deviceId)) {
    publish({ error: 'That microphone is no longer available.' });
    return;
  }
  publish({ busy: true, error: null });
  const target = resolveSwitchDeviceId('audioinput', deviceId);
  const ok = await switchRegisteredRooms('audioinput', target);
  if (!ok) {
    publish({ busy: false, error: "Couldn't switch your microphone. Try again." });
    return;
  }
  publish({ busy: false, micDeviceId: deviceId, error: null });
}

/** Save a speaker preference and switch any active room live. */
export async function chooseSpeaker(deviceId: string | null): Promise<void> {
  if (state.busy) return;
  if (!state.supportsSpeakerSelection) {
    publish({ error: 'Speaker choice is controlled by your system on this browser.' });
    return;
  }
  if (deviceId !== null && !state.speakers.some((device) => device.deviceId === deviceId)) {
    publish({ error: 'That speaker is no longer available.' });
    return;
  }
  publish({ busy: true, error: null });
  const target = resolveSwitchDeviceId('audiooutput', deviceId);
  const ok = await switchRegisteredRooms('audiooutput', target);
  if (!ok) {
    publish({ busy: false, error: "Couldn't switch your speaker. Try again." });
    return;
  }
  publish({ busy: false, speakerDeviceId: deviceId, error: null });
}

function describeLabelRequestError(error: unknown): string {
  const name =
    typeof error === 'object' && error !== null && 'name' in error ? String((error as { name?: unknown }).name) : '';
  switch (name) {
    case 'NotAllowedError':
    case 'PermissionDeniedError':
    case 'SecurityError':
      return 'Microphone access is blocked in your browser settings.';
    case 'NotFoundError':
    case 'DevicesNotFoundError':
      return 'No microphone found.';
    case 'NotReadableError':
    case 'TrackStartError':
      return 'Microphone is unavailable. Close other apps using it and try again.';
    case 'AbortError':
      return 'Microphone access was interrupted. Try again.';
    default:
      return "Couldn't access your microphone. Try again.";
  }
}

/**
 * Explicit user-button helper: request mic permission, immediately stop every
 * returned track, then re-enumerate so real device labels appear. Never keeps
 * or plays the temporary stream.
 */
export async function requestDeviceLabels(): Promise<void> {
  if (state.busy) return;
  const md = mediaDevices();
  if (!state.supportsMicrophoneSelection || !md || typeof md.getUserMedia !== 'function') {
    publish({ error: "Microphone choice isn't available on this browser." });
    return;
  }
  publish({ busy: true, error: null });

  let stream: MediaStream | null = null;
  let failure: string | null = null;
  try {
    stream = await md.getUserMedia({ audio: true });
  } catch (error) {
    failure = describeLabelRequestError(error);
  } finally {
    if (stream) {
      try {
        for (const track of stream.getTracks()) {
          try {
            track.stop();
          } catch {
            /* keep stopping remaining tracks */
          }
        }
      } catch {
        /* ignore malformed stream */
      }
    }
  }

  try {
    await refreshAudioDevices();
  } catch {
    /* refresh logs internally */
  }
  publish({ busy: false, error: failure });
}

/**
 * Build Room options for a new voice/call room from the current session
 * preferences. Selected devices are only included while still present in the
 * latest enumerated device list; otherwise the browser default applies.
 */
export function buildAudioRoomOptions(): RoomOptions {
  initializeState();
  const options: RoomOptions = {};
  const micId = state.micDeviceId;
  if (
    micId !== null &&
    state.supportsMicrophoneSelection &&
    state.microphones.some((device) => device.deviceId === micId)
  ) {
    options.audioCaptureDefaults = { deviceId: micId };
  }
  const speakerId = state.speakerDeviceId;
  if (
    speakerId !== null &&
    state.supportsSpeakerSelection &&
    state.speakers.some((device) => device.deviceId === speakerId)
  ) {
    options.audioOutput = { deviceId: speakerId };
  }
  return options;
}

/**
 * Register the current LiveKit room so preference changes apply live via
 * switchActiveDevice. Returns an idempotent unregister callback; rooms must be
 * unregistered on every teardown/error/disconnect/unmount path.
 */
export function registerActiveAudioRoom(room: Room): () => void {
  activeRooms.add(room);
  let removed = false;
  return () => {
    if (removed) return;
    removed = true;
    activeRooms.delete(room);
  };
}

export function isIosAudioDevice(): boolean {
  if (typeof navigator === 'undefined') return false;
  const ua = navigator.userAgent || '';
  return /iPad|iPhone|iPod/.test(ua) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
}

/** React binding: lists, prefs, support flags, actions; refreshes on mount + devicechange. */
export function useAudioDevices(): AudioDevicesController {
  initializeState();
  const snapshot = useSyncExternalStore(subscribe, getSnapshot, getServerSnapshot);
  useEffect(() => {
    void refreshAudioDevices();
  }, []);
  return {
    ...snapshot,
    chooseMic,
    chooseSpeaker,
    requestDeviceLabels,
    refresh: refreshAudioDevices,
  };
}
