// Client-side validation mirroring the server's Phase 1 rules
// (username 3–32 [a-z0-9_.] lowercased, display_name 1–64, password 8–128,
// bio ≤ 280, avatar_url ≤ 512 http(s) URL, registration code required).
// The server always re-validates; these checks only give fast, local feedback.

export const USERNAME_MIN = 3;
export const USERNAME_MAX = 32;
export const DISPLAY_NAME_MAX = 64;
export const PASSWORD_MIN = 8;
export const PASSWORD_MAX = 128;
export const BIO_MAX = 280;
export const AVATAR_URL_MAX = 512;

const USERNAME_PATTERN = /^[a-z0-9_.]+$/;

/** Server usernames are lowercase; normalize before validating or sending. */
export function normalizeUsername(value: string): string {
  return value.trim().toLowerCase();
}

/**
 * Validate a registration username. Letters are lowercased first so "Alex"
 * passes as "alex"; invalid characters and length still fail with a specific rule.
 */
export function validateUsername(value: string): string | undefined {
  const username = normalizeUsername(value);
  if (username.length === 0) return 'Enter a username.';
  if (username.length < USERNAME_MIN || username.length > USERNAME_MAX) {
    return `Username must be ${USERNAME_MIN}–${USERNAME_MAX} characters.`;
  }
  if (!USERNAME_PATTERN.test(username)) {
    return 'Use only letters, numbers, periods, and underscores.';
  }
  return undefined;
}

export function validateDisplayName(value: string): string | undefined {
  const trimmed = value.trim();
  if (trimmed.length === 0) return 'Enter a display name.';
  if (trimmed.length > DISPLAY_NAME_MAX) return `Display name must be ${DISPLAY_NAME_MAX} characters or fewer.`;
  return undefined;
}

/** Registration passwords are not trimmed. */
export function validatePassword(value: string): string | undefined {
  if (value.length === 0) return 'Enter a password.';
  if (value.length < PASSWORD_MIN) return `Password must be at least ${PASSWORD_MIN} characters.`;
  if (value.length > PASSWORD_MAX) return `Password must be ${PASSWORD_MAX} characters or fewer.`;
  return undefined;
}

export function validateRegistrationCode(value: string): string | undefined {
  if (value.trim().length === 0) return 'Enter your registration code.';
  return undefined;
}

export function validateBio(value: string): string | undefined {
  if (value.trim().length > BIO_MAX) return `Bio must be ${BIO_MAX} characters or fewer.`;
  return undefined;
}

export function validateAvatarUrl(value: string): string | undefined {
  const trimmed = value.trim();
  if (trimmed.length === 0) return undefined;
  if (trimmed.length > AVATAR_URL_MAX) return `Avatar URL must be ${AVATAR_URL_MAX} characters or fewer.`;
  let url: URL;
  try {
    url = new URL(trimmed);
  } catch {
    return 'Enter a full http:// or https:// image URL.';
  }
  if (url.protocol !== 'http:' && url.protocol !== 'https:') {
    return 'Enter a full http:// or https:// image URL.';
  }
  return undefined;
}

// Login only checks that both fields are present; the server stays the
// authority on credentials and never reveals which field was wrong.
export function validateLoginUsername(value: string): string | undefined {
  return value.trim().length === 0 ? 'Enter your username.' : undefined;
}

export function validateLoginPassword(value: string): string | undefined {
  return value.length === 0 ? 'Enter your password.' : undefined;
}
