// Roster composition for voice channels.
//
// While connected to a channel, LiveKit participants are authoritative for the
// live roster (local + remote audio state, speaking); server webhook state
// (`ready.voice_states` / `voice.state.updated`) fills in names/joined_at and
// provides the roster for channels we are not currently joined to. Both sides
// are merged by identity and ordered stably by joined_at ASC, identity ASC.

import type { PublicUser } from '../../lib/auth-api';
import { looksLikeUuid, type VoiceParticipant } from '../../lib/voice';

export interface VoiceLiveParticipant {
  identity: string;
  name: string | null;
  isLocal: boolean;
  isMuted: boolean;
  joinedAt: string | null;
}

export interface VoiceRosterMember {
  identity: string;
  userId: string | null;
  displayName: string;
  username: string | null;
  avatarUrl: string | null;
  isLocal: boolean;
  isSpeaking: boolean;
  isMuted: boolean;
  isDeafened: boolean;
  /** True when LiveKit supplied live state (speaking / mute) for this member. */
  hasLiveState: boolean;
  /** True while this member is publishing a screen share in the active room. */
  isSharingScreen: boolean;
  joinedAt: string | null;
}

export interface BuildVoiceRosterInput {
  channelId: string;
  /** Channel the active LiveKit room is connected/connecting to, if any. */
  liveChannelId: string | null;
  liveParticipants: VoiceLiveParticipant[];
  serverParticipants: VoiceParticipant[];
  speakingIds: ReadonlySet<string>;
  /** Identities currently publishing (or seen publishing) a screen share. */
  sharingScreenIds?: ReadonlySet<string>;
  viewerId: string;
  viewerMuted: boolean;
  viewerDeafened: boolean;
  usersById: Readonly<Record<string, PublicUser>>;
}

export function shortIdentity(identity: string): string {
  const compact = identity.replace(/-/g, '');
  return compact.slice(0, 8) || 'member';
}

function serverParticipantUserId(participant: VoiceParticipant): string | null {
  if (participant.user_id) return participant.user_id;
  return looksLikeUuid(participant.identity) ? participant.identity : null;
}

function fallbackName(name: string | null | undefined, identity: string): string {
  const trimmed = name?.trim();
  if (trimmed) return trimmed;
  return `Member ${shortIdentity(identity)}`;
}

function compareJoined(a: string | null, b: string | null): number {
  if (a && b) {
    const joined = a.localeCompare(b);
    if (joined !== 0) return joined;
  } else if (a) {
    return -1;
  } else if (b) {
    return 1;
  }
  return 0;
}

export function buildVoiceRoster(input: BuildVoiceRosterInput): VoiceRosterMember[] {
  const { channelId, liveChannelId, liveParticipants, serverParticipants, speakingIds, sharingScreenIds, viewerId, usersById } = input;
  const useLive = liveChannelId === channelId;
  const serverByIdentity = new Map<string, VoiceParticipant>();
  for (const participant of serverParticipants) serverByIdentity.set(participant.identity, participant);

  const members = new Map<string, VoiceRosterMember>();

  if (useLive) {
    for (const live of liveParticipants) {
      const server = serverByIdentity.get(live.identity);
      const userId = looksLikeUuid(live.identity) ? live.identity : (server ? serverParticipantUserId(server) : null);
      const known = userId ? usersById[userId] : undefined;
      const isLocal = live.isLocal || (userId !== null && userId === viewerId);
      const isMuted = isLocal ? input.viewerMuted || input.viewerDeafened || live.isMuted : live.isMuted;
      members.set(live.identity, {
        identity: live.identity,
        userId,
        displayName: known?.display_name ?? fallbackName(live.name ?? server?.name, live.identity),
        username: known?.username ?? null,
        avatarUrl: known?.avatar_url ?? null,
        isLocal,
        isSpeaking: !isMuted && speakingIds.has(live.identity),
        isMuted,
        isDeafened: isLocal && input.viewerDeafened,
        hasLiveState: true,
        isSharingScreen: Boolean(sharingScreenIds?.has(live.identity)),
        joinedAt: live.joinedAt ?? server?.joined_at ?? null,
      });
    }
  }

  for (const server of serverParticipants) {
    if (members.has(server.identity)) continue;
    const userId = serverParticipantUserId(server);
    const known = userId ? usersById[userId] : undefined;
    const isLocal = userId !== null && userId === viewerId;
    members.set(server.identity, {
      identity: server.identity,
      userId,
      displayName: known?.display_name ?? fallbackName(server.name, server.identity),
      username: known?.username ?? null,
      avatarUrl: known?.avatar_url ?? null,
      isLocal,
      isSpeaking: false,
      isMuted: false,
      isDeafened: false,
      hasLiveState: false,
      isSharingScreen: false,
      joinedAt: server.joined_at,
    });
  }

  return Array.from(members.values()).sort((a, b) => {
    const joined = compareJoined(a.joinedAt, b.joinedAt);
    if (joined !== 0) return joined;
    return a.identity.localeCompare(b.identity);
  });
}
