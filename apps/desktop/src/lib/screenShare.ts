// Screen sharing helpers shared by 1:1 calls and voice channels.
//
// Single-sharer rule: one participant publishes a screen share per room.
// When races happen, the lexicographically smaller LiveKit identity wins
// (identities are normally user UUIDs, lowercase hex, so raw string comparison
// is deterministic across clients). Screen share capture is video-only.

import {
  Track,
  type RemoteParticipant,
  type Room,
  type ScreenShareCaptureOptions,
  type TrackPublication,
} from 'livekit-client';

/** Explicit capture options: video-only, readable 720p at 24 fps. */
export const SCREEN_SHARE_CAPTURE_OPTIONS: ScreenShareCaptureOptions = {
  audio: false,
  video: true,
  resolution: { width: 1280, height: 720, frameRate: 24 },
  systemAudio: 'exclude',
};

/** True when this browser exposes screen capture (desktop browsers). */
export function isScreenShareSupported(): boolean {
  if (typeof navigator === 'undefined') return false;
  const mediaDevices = navigator.mediaDevices;
  return Boolean(mediaDevices && typeof mediaDevices.getDisplayMedia === 'function');
}

/** True for user-cancel/closed-picker failures (silent, never toasted). */
export function isScreenShareCancelError(error: unknown): boolean {
  let current: unknown = error;
  for (let depth = 0; depth < 3 && current; depth += 1) {
    if (typeof current === 'object' && 'name' in current) {
      const name = String((current as { name?: unknown }).name ?? '');
      if (name === 'NotAllowedError' || name === 'AbortError' || name === 'NotFoundError') return true;
    }
    current =
      typeof current === 'object' && 'cause' in current
        ? (current as { cause?: unknown }).cause
        : undefined;
  }
  return false;
}

/** True when a remote audio publication/track belongs to screen-share audio (ignored). */
export function isScreenShareAudio(
  publication: Pick<TrackPublication, 'source'> | null | undefined,
  track?: { source?: Track.Source } | null,
): boolean {
  return (
    publication?.source === Track.Source.ScreenShareAudio ||
    track?.source === Track.Source.ScreenShareAudio
  );
}

export interface LocalScreenShare {
  publication: TrackPublication;
  track: Track | null;
}

/** Local screen-share publication when this participant is publishing one. */
export function getLocalScreenShare(room: Room | null | undefined): LocalScreenShare | null {
  if (!room) return null;
  try {
    const publication = room.localParticipant.getTrackPublication(Track.Source.ScreenShare) ?? null;
    if (!publication) return null;
    return { publication, track: publication.track ?? null };
  } catch {
    return null;
  }
}

export interface RemoteScreenShare {
  participant: RemoteParticipant;
  publication: TrackPublication;
  identity: string;
  track: Track | null;
}

/**
 * Remote participants publishing a video screen share, sorted by identity
 * ascending (the smallest identity is the single-sharer winner).
 */
export function listRemoteScreenShares(
  participants: Iterable<RemoteParticipant>,
): RemoteScreenShare[] {
  const shares: RemoteScreenShare[] = [];
  for (const participant of participants) {
    const publication = participant.getTrackPublication(Track.Source.ScreenShare) ?? null;
    if (!publication) continue;
    shares.push({
      participant,
      publication,
      identity: participant.identity,
      track: publication.track ?? null,
    });
  }
  shares.sort((a, b) => (a.identity < b.identity ? -1 : a.identity > b.identity ? 1 : 0));
  return shares;
}

/** Smaller identity wins; equal identities (should not happen) keep the local share. */
export function localWinsScreenShareRace(localIdentity: string, remoteIdentity: string): boolean {
  return localIdentity <= remoteIdentity;
}

/**
 * Best-effort stop of a local screen share before tearing a room down.
 * LiveKit also stops local tracks on disconnect; this unpublishes/cancels
 * capture explicitly and swallows all errors (logout/teardown paths).
 */
export function stopLocalScreenShareBestEffort(room: Room | null | undefined): void {
  if (!room) return;
  try {
    const local = room.localParticipant;
    if (!local.getTrackPublication(Track.Source.ScreenShare)) return;
    void Promise.resolve(local.setScreenShareEnabled(false)).catch(() => undefined);
  } catch {
    /* best-effort cleanup only */
  }
}
