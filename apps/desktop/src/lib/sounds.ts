// Cordial Tones — synthesized Web Audio sound engine (no assets, no storage).
//
// Frozen public API is imported by UI/providers. All settings/state are
// module-level in memory and reset on reload. AudioContext is created lazily
// only from a user gesture via unlockSounds()/previewSound()/installSoundUnlock.
// Every public entry point is defensive: missing window/AudioContext or browser
// limits become silent no-ops and never throw into call/voice/message flows.

import { useSyncExternalStore } from 'react';

export type SoundCategory = 'messages' | 'calls' | 'voice' | 'ui';

export type SoundEvent =
  | 'message.received'
  | 'message.mention'
  | 'friend.request'
  | 'friend.accepted'
  | 'call.connected'
  | 'call.ended'
  | 'call.missed'
  | 'voice.join'
  | 'voice.leave'
  | 'voice.participant.join'
  | 'voice.participant.leave'
  | 'ui.toggle';

export type CallToneKind = 'incoming' | 'outgoing';

export interface SoundSettings {
  enabled: boolean;
  volume: number;
  categories: Record<SoundCategory, boolean>;
}

export const DEFAULT_SOUND_SETTINGS: SoundSettings = Object.freeze({
  enabled: true,
  volume: 0.6,
  categories: Object.freeze({ messages: true, calls: true, voice: true, ui: false }),
}) as SoundSettings;

// ---- Musical constants (Hz) + sound design knobs ----
const E4 = 329.63;
const G4 = 391.995;
const B4 = 493.88;
const C5 = 523.25;
const E5 = 659.25;
const G5 = 783.99;
const B5 = 987.77;
const C6 = 1046.5;

const MASTER_SCALE = 0.55; // master gain = settings.volume * 0.55
const ATTACK = 0.008;
const DEFAULT_FILTER_HZ = 3300;
const FILTER_Q = 0.4;
const PAN_AMOUNT = 0.12;
const SILENCE = 0.0001;

const MESSAGE_COALESCE_MS = 1200; // shared received + mention budget
const PARTICIPANT_COALESCE_MS = 800; // shared voice participant join/leave budget
const FRIEND_COALESCE_MS = 300;
const UI_COALESCE_MS = 40;

const INCOMING_PERIOD = 2.0;
const OUTGOING_PERIOD = 2.6;
const LOOP_TICK_MS = 250;
const LOOP_LOOKAHEAD = 0.55;
const LOOP_STOP_RAMP = 0.07;

interface NoteSpec {
  freq: number;
  at: number;
  decay: number;
}

interface EventSpec {
  category: SoundCategory;
  notes: NoteSpec[];
  gain: number;
  filterHz?: number;
  coalesceKey?: 'message' | 'participant' | 'friend' | 'ui';
  coalesceMs?: number;
}

const EVENT_SPECS: Record<SoundEvent, EventSpec> = {
  'message.received': {
    category: 'messages',
    notes: [
      { freq: G5, at: 0, decay: 0.25 },
      { freq: C6, at: 0.09, decay: 0.25 },
    ],
    gain: 0.92,
    filterHz: 3300,
    coalesceKey: 'message',
    coalesceMs: MESSAGE_COALESCE_MS,
  },
  'message.mention': {
    category: 'messages',
    notes: [
      { freq: E5, at: 0, decay: 0.31 },
      { freq: G5, at: 0.08, decay: 0.31 },
      { freq: B5, at: 0.16, decay: 0.34 },
    ],
    gain: 1.12,
    filterHz: 3500,
    coalesceKey: 'message',
    coalesceMs: MESSAGE_COALESCE_MS,
  },
  'friend.request': {
    category: 'messages',
    notes: [
      { freq: G5, at: 0, decay: 0.32 },
      { freq: B5, at: 0.11, decay: 0.34 },
    ],
    gain: 0.92,
    filterHz: 3300,
    coalesceKey: 'friend',
    coalesceMs: FRIEND_COALESCE_MS,
  },
  'friend.accepted': {
    category: 'messages',
    notes: [
      { freq: E5, at: 0, decay: 0.38 },
      { freq: G5, at: 0.13, decay: 0.38 },
      { freq: B5, at: 0.26, decay: 0.4 },
    ],
    gain: 0.95,
    filterHz: 3300,
    coalesceKey: 'friend',
    coalesceMs: FRIEND_COALESCE_MS,
  },
  'call.connected': {
    category: 'calls',
    notes: [
      { freq: C5, at: 0, decay: 0.35 },
      { freq: E5, at: 0.07, decay: 0.35 },
      { freq: G5, at: 0.14, decay: 0.37 },
    ],
    gain: 0.95,
    filterHz: 3300,
  },
  'call.ended': {
    category: 'calls',
    notes: [
      { freq: B5, at: 0, decay: 0.4 },
      { freq: G5, at: 0.14, decay: 0.4 },
    ],
    gain: 0.82,
    filterHz: 3000,
  },
  'call.missed': {
    category: 'calls',
    notes: [
      { freq: E4, at: 0, decay: 0.4 },
      { freq: G4, at: 0.13, decay: 0.4 },
      { freq: E4, at: 0.26, decay: 0.42 },
    ],
    gain: 0.8,
    filterHz: 2600,
  },
  'voice.join': {
    category: 'voice',
    notes: [
      { freq: G5, at: 0, decay: 0.28 },
      { freq: B5, at: 0.07, decay: 0.3 },
    ],
    gain: 0.86,
    filterHz: 3200,
  },
  'voice.leave': {
    category: 'voice',
    notes: [
      { freq: B5, at: 0, decay: 0.28 },
      { freq: G5, at: 0.07, decay: 0.3 },
    ],
    gain: 0.86,
    filterHz: 3200,
  },
  'voice.participant.join': {
    category: 'voice',
    notes: [{ freq: C6, at: 0, decay: 0.3 }],
    gain: 0.4,
    filterHz: 3200,
    coalesceKey: 'participant',
    coalesceMs: PARTICIPANT_COALESCE_MS,
  },
  'voice.participant.leave': {
    category: 'voice',
    notes: [{ freq: G5, at: 0, decay: 0.3 }],
    gain: 0.4,
    filterHz: 3200,
    coalesceKey: 'participant',
    coalesceMs: PARTICIPANT_COALESCE_MS,
  },
  'ui.toggle': {
    category: 'ui',
    notes: [{ freq: C6, at: 0, decay: 0.045 }],
    gain: 0.32,
    filterHz: 3000,
    coalesceKey: 'ui',
    coalesceMs: UI_COALESCE_MS,
  },
};

const INCOMING_NOTES: NoteSpec[] = [
  { freq: E5, at: 0, decay: 0.42 },
  { freq: G5, at: 0.14, decay: 0.42 },
  { freq: B5, at: 0.28, decay: 0.44 },
];
const OUTGOING_NOTES: NoteSpec[] = [
  { freq: E4, at: 0, decay: 0.18 },
  { freq: B4, at: 0.16, decay: 0.18 },
];

// ---- Settings store (in-memory only) ----
let currentSettings: SoundSettings = DEFAULT_SOUND_SETTINGS;
const settingsListeners = new Set<() => void>();

function notifySettings(): void {
  for (const listener of Array.from(settingsListeners)) {
    try {
      listener();
    } catch {
      /* keep remaining subscribers alive */
    }
  }
}

export function getSoundSettings(): SoundSettings {
  return currentSettings;
}

export function subscribeSoundSettings(listener: () => void): () => void {
  settingsListeners.add(listener);
  return () => {
    settingsListeners.delete(listener);
  };
}

export function useSoundSettings(): SoundSettings {
  return useSyncExternalStore(subscribeSoundSettings, getSoundSettings, getSoundSettings);
}

function clampVolume(value: number): number {
  if (!Number.isFinite(value)) return currentSettings.volume;
  return Math.min(1, Math.max(0, value));
}

export function updateSoundSettings(patch: {
  enabled?: boolean;
  volume?: number;
  categories?: Partial<Record<SoundCategory, boolean>>;
}): SoundSettings {
  try {
    const nextEnabled = typeof patch.enabled === 'boolean' ? patch.enabled : currentSettings.enabled;
    const nextVolume = typeof patch.volume === 'number' ? clampVolume(patch.volume) : currentSettings.volume;
    const keys: SoundCategory[] = ['messages', 'calls', 'voice', 'ui'];
    let categoriesChanged = false;
    const nextCategories = { ...currentSettings.categories };
    for (const key of keys) {
      const value = patch.categories?.[key];
      if (typeof value === 'boolean' && value !== nextCategories[key]) {
        nextCategories[key] = value;
        categoriesChanged = true;
      }
    }
    if (nextEnabled === currentSettings.enabled && nextVolume === currentSettings.volume && !categoriesChanged) {
      return currentSettings;
    }
    currentSettings = Object.freeze({
      enabled: nextEnabled,
      volume: nextVolume,
      categories: Object.freeze(nextCategories) as Record<SoundCategory, boolean>,
    });
    if (!currentSettings.enabled || !currentSettings.categories.calls) {
      stopActiveCallTone();
    }
    rampMasterGain();
    notifySettings();
    return currentSettings;
  } catch {
    return currentSettings;
  }
}

// ---- Audio context / master graph ----
let audioContext: AudioContext | null = null;
let masterGain: GainNode | null = null;
let unlocked = false;
let unsupported = false;
let callActive = false;
const lastPlayedAt: Partial<Record<'message' | 'participant' | 'friend' | 'ui', number>> = {};

interface Voice {
  oscillators: OscillatorNode[];
  nodes: AudioNode[];
  disposed: boolean;
  cleanup: () => void;
}

const activeOneShots = new Set<Voice>();

function masterLevel(): number {
  return currentSettings.volume * MASTER_SCALE;
}

function rampMasterGain(): void {
  if (!audioContext || !masterGain) return;
  try {
    const now = audioContext.currentTime;
    const target = masterLevel();
    const param = masterGain.gain;
    param.cancelScheduledValues(now);
    param.setValueAtTime(typeof param.value === 'number' ? param.value : target, now);
    param.linearRampToValueAtTime(target, now + 0.05);
  } catch {
    /* ignore */
  }
}

function audioCtor(): (new () => AudioContext) | null {
  if (typeof window === 'undefined') return null;
  const w = window as typeof window & { webkitAudioContext?: typeof AudioContext };
  return (w.AudioContext ?? w.webkitAudioContext ?? null) as (new () => AudioContext) | null;
}

export function unlockSounds(): void {
  if (typeof window === 'undefined' || unsupported) return;
  try {
    if (unlocked && audioContext) {
      if (audioContext.state === 'suspended') void audioContext.resume().catch(() => undefined);
      return;
    }
    const Ctor = audioCtor();
    if (!Ctor) {
      unsupported = true;
      return;
    }
    const ctx = new Ctor();
    const gain = ctx.createGain();
    gain.gain.value = masterLevel();
    gain.connect(ctx.destination);
    audioContext = ctx;
    masterGain = gain;
    unlocked = true;
    if (ctx.state === 'suspended') void ctx.resume().catch(() => undefined);
  } catch {
    try {
      masterGain?.disconnect();
    } catch {
      /* ignore */
    }
    audioContext = null;
    masterGain = null;
    unlocked = false;
    unsupported = true;
  }
}

export function installSoundUnlock(): () => void {
  if (typeof window === 'undefined') return () => undefined;
  const handler = (): void => {
    unlockSounds();
    if (unlocked || unsupported) remove();
  };
  const remove = (): void => {
    if (typeof window === 'undefined') return;
    try {
      window.removeEventListener('pointerdown', handler);
      window.removeEventListener('keydown', handler);
      window.removeEventListener('touchstart', handler);
    } catch {
      /* ignore */
    }
  };
  try {
    window.addEventListener('pointerdown', handler, { passive: true });
    window.addEventListener('keydown', handler, { passive: true });
    window.addEventListener('touchstart', handler, { passive: true });
  } catch {
    /* ignore */
  }
  return remove;
}

// ---- Scheduling primitives ----
function disconnectQuiet(nodes: AudioNode[]): void {
  for (const node of nodes) {
    try {
      node.disconnect();
    } catch {
      /* already disconnected */
    }
  }
}

function scheduleVoice(
  ctx: AudioContext,
  destination: AudioNode,
  baseTime: number,
  notes: NoteSpec[],
  options: {
    gain: number;
    filterHz: number;
    track: Set<Voice>;
    onDisposed?: () => void;
  },
): Voice | null {
  if (notes.length === 0) return null;
  const voice: Voice = {
    oscillators: [],
    nodes: [],
    disposed: false,
    cleanup: () => undefined,
  };
  const cleanup = (): void => {
    if (voice.disposed) return;
    voice.disposed = true;
    options.track.delete(voice);
    disconnectQuiet(voice.nodes);
    try {
      options.onDisposed?.();
    } catch {
      /* ignore */
    }
  };
  voice.cleanup = cleanup;

  try {
    const bus = ctx.createGain();
    bus.gain.value = options.gain;
    bus.connect(destination);
    voice.nodes.push(bus);

    notes.forEach((note, index) => {
      const noteStart = baseTime + note.at;
      const mix = ctx.createGain();
      mix.gain.value = 1;
      voice.nodes.push(mix);

      let tail: AudioNode = mix;
      if (typeof ctx.createBiquadFilter === 'function') {
        const filter = ctx.createBiquadFilter();
        filter.type = 'lowpass';
        filter.frequency.setValueAtTime(options.filterHz, noteStart);
        filter.Q.setValueAtTime(FILTER_Q, noteStart);
        mix.connect(filter);
        voice.nodes.push(filter);
        tail = filter;
      }
      if (typeof ctx.createStereoPanner === 'function') {
        const panner = ctx.createStereoPanner();
        const pan = index % 2 === 0 ? -PAN_AMOUNT : PAN_AMOUNT;
        panner.pan.setValueAtTime(pan, noteStart);
        tail.connect(panner);
        voice.nodes.push(panner);
        tail = panner;
      }
      tail.connect(bus);

      const layers: Array<{ type: OscillatorType; ratio: number; peak: number; decay: number }> = [
        { type: 'sine', ratio: 1, peak: 0.65, decay: note.decay },
        { type: 'triangle', ratio: 2, peak: 0.12, decay: note.decay * 0.85 },
        { type: 'sine', ratio: 4, peak: 0.05, decay: note.decay * 0.55 },
      ];
      for (const layer of layers) {
        const osc = ctx.createOscillator();
        const env = ctx.createGain();
        osc.type = layer.type;
        try {
          osc.frequency.setValueAtTime(note.freq * layer.ratio, noteStart);
        } catch {
          osc.frequency.value = note.freq * layer.ratio;
        }
        osc.connect(env);
        env.connect(mix);
        voice.nodes.push(osc, env);
        const attackEnd = noteStart + ATTACK;
        const decayEnd = attackEnd + layer.decay;
        try {
          env.gain.setValueAtTime(SILENCE, noteStart);
          env.gain.linearRampToValueAtTime(layer.peak, attackEnd);
          env.gain.exponentialRampToValueAtTime(SILENCE, decayEnd);
        } catch {
          /* ignore envelope errors */
        }
        try {
          osc.start(noteStart);
          osc.stop(decayEnd + 0.03);
        } catch {
          /* ignore source scheduling errors */
        }
        voice.oscillators.push(osc);
      }
    });

    let remaining = voice.oscillators.length;
    for (const osc of voice.oscillators) {
      try {
        osc.onended = () => {
          remaining -= 1;
          if (remaining <= 0) cleanup();
        };
      } catch {
        /* ignore */
      }
    }
    options.track.add(voice);
    return voice;
  } catch {
    cleanup();
    return null;
  }
}

function stopVoice(voice: Voice, stopAt?: number, immediateCleanup = false): void {
  for (const osc of voice.oscillators) {
    try {
      if (typeof stopAt === 'number') osc.stop(stopAt);
      else osc.stop();
    } catch {
      /* may already be stopped */
    }
  }
  if (immediateCleanup) voice.cleanup();
}

function killAllOneShots(): void {
  for (const voice of Array.from(activeOneShots)) {
    stopVoice(voice, undefined, true);
  }
}

function tryResume(ctx: AudioContext): void {
  try {
    if (ctx.state === 'suspended') void ctx.resume().catch(() => undefined);
  } catch {
    /* ignore */
  }
}

function passesCoalesce(spec: EventSpec): boolean {
  if (!spec.coalesceKey || !spec.coalesceMs) return true;
  const now = Date.now();
  const last = lastPlayedAt[spec.coalesceKey] ?? 0;
  if (now - last < spec.coalesceMs) return false;
  lastPlayedAt[spec.coalesceKey] = now;
  return true;
}

export function playSound(event: SoundEvent, options?: { preview?: boolean }): void {
  try {
    if (typeof window === 'undefined') return;
    const preview = options?.preview === true;
    const ctx = audioContext;
    const master = masterGain;
    const spec = EVENT_SPECS[event];
    if (!spec || !unlocked || !ctx || !master) return;
    if (!preview) {
      if (!currentSettings.enabled || !currentSettings.categories[spec.category]) return;
      if (callActive && spec.category !== 'calls') return;
      if (!passesCoalesce(spec)) return;
    }
    tryResume(ctx);
    scheduleVoice(ctx, master, ctx.currentTime, spec.notes, {
      gain: spec.gain,
      filterHz: spec.filterHz ?? DEFAULT_FILTER_HZ,
      track: activeOneShots,
    });
  } catch {
    /* never let audio errors escape */
  }
}

export function previewSound(event: SoundEvent = 'message.mention'): void {
  try {
    unlockSounds();
    playSound(event, { preview: true });
  } catch {
    /* ignore */
  }
}

export function setCallActive(active: boolean): void {
  callActive = active === true;
}

// ---- Looping call tones ----
interface CallToneState {
  kind: CallToneKind;
  bus: GainNode;
  timer: number | null;
  nextPhraseAt: number;
  loopGain: number;
  voices: Set<Voice>;
  stopped: boolean;
}

let activeCallTone: CallToneState | null = null;

function loopGainFor(kind: CallToneKind): number {
  return kind === 'incoming' ? 0.55 : 0.3;
}

function loopPeriod(kind: CallToneKind): number {
  return kind === 'incoming' ? INCOMING_PERIOD : OUTGOING_PERIOD;
}

function tickCallTone(state: CallToneState): void {
  if (state.stopped) return;
  const ctx = audioContext;
  if (!ctx || !currentSettings.enabled || !currentSettings.categories.calls) {
    stopCallToneState(state);
    return;
  }
  try {
    const now = ctx.currentTime;
    if (state.nextPhraseAt < now) state.nextPhraseAt = now;
    if (state.nextPhraseAt <= now + LOOP_LOOKAHEAD) {
      const startAt = state.nextPhraseAt;
      const isIncoming = state.kind === 'incoming';
      scheduleVoice(ctx, state.bus, startAt, isIncoming ? INCOMING_NOTES : OUTGOING_NOTES, {
        gain: 1,
        filterHz: isIncoming ? 3300 : 1200,
        track: state.voices,
        onDisposed: () => {
          if (state.stopped && state.voices.size === 0) {
            try {
              state.bus.disconnect();
            } catch {
              /* ignore */
            }
          }
        },
      });
      state.nextPhraseAt = startAt + loopPeriod(state.kind);
    }
  } catch {
    stopCallToneState(state);
  }
}

function stopCallToneState(state: CallToneState | null): void {
  if (!state || state.stopped) return;
  state.stopped = true;
  if (state.timer !== null) {
    try {
      window.clearInterval(state.timer);
    } catch {
      /* ignore */
    }
    state.timer = null;
  }
  if (activeCallTone === state) activeCallTone = null;
  const ctx = audioContext;
  const now = ctx ? ctx.currentTime : 0;
  try {
    const param = state.bus.gain;
    param.cancelScheduledValues(now);
    param.setValueAtTime(state.loopGain, now);
    param.linearRampToValueAtTime(0, now + LOOP_STOP_RAMP);
  } catch {
    /* ignore */
  }
  const stopAt = now + LOOP_STOP_RAMP + 0.01;
  if (state.voices.size === 0) {
    try {
      state.bus.disconnect();
    } catch {
      /* ignore */
    }
    return;
  }
  for (const voice of Array.from(state.voices)) {
    stopVoice(voice, stopAt, false);
  }
}

function stopActiveCallTone(): void {
  if (activeCallTone) stopCallToneState(activeCallTone);
}

export function startCallTone(kind: CallToneKind): () => void {
  const noop = (): void => undefined;
  try {
    stopActiveCallTone();
    if (typeof window === 'undefined') return noop;
    const ctx = audioContext;
    const master = masterGain;
    if (!unlocked || !ctx || !master) return noop;
    if (!currentSettings.enabled || !currentSettings.categories.calls) return noop;
    tryResume(ctx);
    const loopGain = loopGainFor(kind);
    const bus = ctx.createGain();
    bus.gain.value = loopGain;
    bus.connect(master);
    const state: CallToneState = {
      kind,
      bus,
      timer: null,
      nextPhraseAt: ctx.currentTime,
      loopGain,
      voices: new Set<Voice>(),
      stopped: false,
    };
    activeCallTone = state;
    tickCallTone(state);
    if (!state.stopped) {
      try {
        state.timer = window.setInterval(() => tickCallTone(state), LOOP_TICK_MS);
      } catch {
        state.timer = null;
      }
    }
    let stoppedByCaller = false;
    return () => {
      if (stoppedByCaller) return;
      stoppedByCaller = true;
      stopCallToneState(state);
    };
  } catch {
    stopActiveCallTone();
    return noop;
  }
}

export function stopAllSounds(): void {
  try {
    stopActiveCallTone();
    killAllOneShots();
  } catch {
    /* ignore */
  }
}
