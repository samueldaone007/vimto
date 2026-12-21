// Client-side validation mirroring the Phase 2 server rules:
//   community name 1–64, description ≤ 512, icon_url ≤ 512 http(s);
//   channel name 1–32 [a-z0-9_-] (lowercased), topic ≤ 256, position 0–1000;
//   invite codes are trimmed, uppercased, and spaces removed before sending.

import { AVATAR_URL_MAX, validateAvatarUrl } from '../auth/validation';

export const COMMUNITY_NAME_MAX = 64;
export const DESCRIPTION_MAX = 512;
export const CHANNEL_NAME_MAX = 32;
export const TOPIC_MAX = 256;
export const POSITION_MIN = 0;
export const POSITION_MAX = 1000;

const CHANNEL_NAME_PATTERN = /^[a-z0-9_-]+$/;

/** Trim, uppercase, and drop whitespace (typed or pasted) from an invite code. */
export function normalizeInviteCode(value: string): string {
  return value.replace(/\s+/g, '').trim().toUpperCase();
}

export function validateCommunityName(value: string): string | undefined {
  const trimmed = value.trim();
  if (trimmed.length === 0) return 'Enter a community name.';
  if (trimmed.length > COMMUNITY_NAME_MAX) return `Community name must be ${COMMUNITY_NAME_MAX} characters or fewer.`;
  return undefined;
}

export function validateDescription(value: string): string | undefined {
  if (value.trim().length > DESCRIPTION_MAX) return `Description must be ${DESCRIPTION_MAX} characters or fewer.`;
  return undefined;
}

export function validateIconUrl(value: string): string | undefined {
  return validateAvatarUrl(value);
}

export { AVATAR_URL_MAX as ICON_URL_MAX };

export function validateInviteCode(value: string): string | undefined {
  if (normalizeInviteCode(value).length === 0) return 'Enter an invite code.';
  return undefined;
}

export function validateChannelName(value: string): string | undefined {
  const name = value.trim().toLowerCase();
  if (name.length === 0) return 'Enter a channel name.';
  if (name.length > CHANNEL_NAME_MAX) return `Channel name must be ${CHANNEL_NAME_MAX} characters or fewer.`;
  if (!CHANNEL_NAME_PATTERN.test(name)) {
    return 'Channel names can only use lowercase letters, numbers, underscores, and hyphens.';
  }
  return undefined;
}

export function validateTopic(value: string): string | undefined {
  if (value.trim().length > TOPIC_MAX) return `Topic must be ${TOPIC_MAX} characters or fewer.`;
  return undefined;
}

export function validatePosition(value: string): string | undefined {
  const trimmed = value.trim();
  if (trimmed.length === 0) return 'Enter a position between 0 and 1000.';
  if (!/^\d+$/.test(trimmed)) return 'Enter a whole number between 0 and 1000.';
  const parsed = Number.parseInt(trimmed, 10);
  if (!Number.isFinite(parsed) || parsed < POSITION_MIN || parsed > POSITION_MAX) {
    return `Position must be between ${POSITION_MIN} and ${POSITION_MAX}.`;
  }
  return undefined;
}
