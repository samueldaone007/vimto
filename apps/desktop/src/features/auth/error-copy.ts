// Maps API failures to the normative Cordial Press microcopy (docs/design/UX_SPEC.md §6.4)
// so forms never show raw transport errors or guess which field was wrong.

import { ApiError } from '../../lib/api';

export type AuthMode = 'login' | 'register';

export interface AlertCopy {
  tone: 'danger' | 'warning';
  icon: 'wifi-off' | 'triangle-alert' | 'clock';
  message: string;
  /** Where keyboard focus should go after the error is announced. */
  focus: 'alert' | 'password';
}

export interface RegisterErrorCopy extends AlertCopy {
  /** When set, the message belongs under this field instead of in the form alert. */
  field?: 'username' | 'registration_code';
}

export function isOffline(): boolean {
  return typeof navigator !== 'undefined' && navigator.onLine === false;
}

/** "45 seconds" / "2 minutes" for Retry-After copy and countdowns. */
export function formatRetryAfter(totalSeconds: number): string {
  const seconds = Math.max(1, Math.ceil(totalSeconds));
  if (seconds < 60) return `${seconds} ${seconds === 1 ? 'second' : 'seconds'}`;
  const minutes = Math.ceil(seconds / 60);
  return `${minutes} ${minutes === 1 ? 'minute' : 'minutes'}`;
}

export function rateLimitMessage(retryAfterSecs?: number | null): string {
  if (typeof retryAfterSecs === 'number' && Number.isFinite(retryAfterSecs) && retryAfterSecs > 0) {
    return `Too many attempts. Try again in ${formatRetryAfter(retryAfterSecs)}.`;
  }
  return 'Too many attempts. Try again in a moment.';
}

export function networkMessage(mode: AuthMode): string {
  if (isOffline()) {
    return mode === 'register'
      ? "You're offline. Connect to the internet to create your account."
      : "You're offline. Connect to the internet to sign in.";
  }
  return "Can't reach Vimto right now. Try again in a moment.";
}

function connectivityCopy(mode: AuthMode): AlertCopy {
  const offline = isOffline();
  return {
    tone: 'danger',
    icon: offline ? 'wifi-off' : 'triangle-alert',
    message: networkMessage(mode),
    focus: 'alert',
  };
}

function serverErrorCopy(): AlertCopy {
  return {
    tone: 'danger',
    icon: 'triangle-alert',
    message: 'Something went wrong on our side. Try again.',
    focus: 'alert',
  };
}

/** Login errors: 401 is always the generic credentials message. */
export function describeLoginError(error: unknown): AlertCopy {
  if (!(error instanceof ApiError)) return serverErrorCopy();

  if (error.isConnectivityError) return connectivityCopy('login');

  switch (error.status) {
    case 401:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: 'Incorrect username or password.',
        focus: 'password',
      };
    case 429:
      return {
        tone: 'warning',
        icon: 'clock',
        message: rateLimitMessage(error.retryAfterSecs),
        focus: 'alert',
      };
    case 400:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: error.message || 'Check your username and password, then try again.',
        focus: 'alert',
      };
    default:
      if (error.kind === 'parse' || (error.status !== null && error.status >= 500)) return serverErrorCopy();
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: error.message || 'Something went wrong on our side. Try again.',
        focus: 'alert',
      };
  }
}

/** Register errors: 403 = bad registration code, 409 = username taken (both field-level). */
export function describeRegisterError(error: unknown): RegisterErrorCopy {
  if (!(error instanceof ApiError)) return serverErrorCopy();

  if (error.isConnectivityError) return connectivityCopy('register');

  switch (error.status) {
    case 403:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: "That registration code isn't valid or has already been used.",
        focus: 'alert',
        field: 'registration_code',
      };
    case 409:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: 'That username is already taken. Try another.',
        focus: 'alert',
        field: 'username',
      };
    case 429:
      return {
        tone: 'warning',
        icon: 'clock',
        message: rateLimitMessage(error.retryAfterSecs),
        focus: 'alert',
      };
    case 400:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: error.message || 'Check the highlighted fields and try again.',
        focus: 'alert',
      };
    default:
      if (error.kind === 'parse' || (error.status !== null && error.status >= 500)) return serverErrorCopy();
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: error.message || 'Something went wrong on our side. Try again.',
        focus: 'alert',
      };
  }
}

/** Profile save failures shown inline in the profile editor. */
export function describeProfileError(error: unknown): string {
  if (!(error instanceof ApiError)) return "Couldn't save your profile. Try again.";
  if (error.isConnectivityError) {
    return isOffline()
      ? "You're offline. Reconnect to save your profile."
      : "Can't reach Vimto right now. Try again in a moment.";
  }
  if (error.status === 429) return rateLimitMessage(error.retryAfterSecs);
  if (error.status === 400) return error.message || 'Check the highlighted fields and try again.';
  return "Couldn't save your profile. Try again.";
}

// ==========================================================================
// Phase 2 — communities, members/roles and channels
// ==========================================================================

export function isAbortError(error: unknown): boolean {
  return (
    (error instanceof DOMException && error.name === 'AbortError') ||
    (error instanceof Error && error.name === 'AbortError')
  );
}

/** True when an ApiError represents a rejected/expired session (handled by the auth provider). */
export function isSessionExpiredError(error: unknown): boolean {
  return error instanceof ApiError && error.code === 'SESSION_EXPIRED';
}

export interface JoinErrorCopy {
  /** `field` = inline invite-code error; `form` = alert band; `already-member` = 409 handling. */
  kind: 'field' | 'form' | 'already-member';
  tone: 'danger' | 'warning';
  icon: 'wifi-off' | 'triangle-alert' | 'clock';
  message: string;
  retryAfterSecs: number | null;
}

/** Join-by-invite-code failures (F-03). Invalid/expired codes never distinguish. */
export function describeJoinError(error: unknown): JoinErrorCopy {
  if (!(error instanceof ApiError)) {
    return {
      kind: 'form',
      tone: 'danger',
      icon: 'triangle-alert',
      message: 'Something went wrong on our side. Try again.',
      retryAfterSecs: null,
    };
  }
  if (error.isConnectivityError) {
    return isOffline()
      ? {
          kind: 'form',
          tone: 'danger',
          icon: 'wifi-off',
          message: "You're offline. Connect to the internet to join a community.",
          retryAfterSecs: null,
        }
      : {
          kind: 'form',
          tone: 'danger',
          icon: 'triangle-alert',
          message: "Can't reach Vimto right now. Try again in a moment.",
          retryAfterSecs: null,
        };
  }
  switch (error.status) {
    case 404:
      return {
        kind: 'field',
        tone: 'danger',
        icon: 'triangle-alert',
        message: 'That invite code is invalid or has expired.',
        retryAfterSecs: null,
      };
    case 409:
      return {
        kind: 'already-member',
        tone: 'warning',
        icon: 'triangle-alert',
        message: "You're already a member of this community.",
        retryAfterSecs: null,
      };
    case 429:
      return {
        kind: 'form',
        tone: 'warning',
        icon: 'clock',
        message: rateLimitMessage(error.retryAfterSecs),
        retryAfterSecs: error.retryAfterSecs,
      };
    case 400:
      return {
        kind: 'form',
        tone: 'danger',
        icon: 'triangle-alert',
        message: error.message || 'Check the invite code and try again.',
        retryAfterSecs: null,
      };
    default:
      return {
        kind: 'form',
        tone: 'danger',
        icon: 'triangle-alert',
        message: 'Something went wrong on our side. Try again.',
        retryAfterSecs: null,
      };
  }
}

/**
 * Generic mapping for management mutations (community/channel/member actions).
 * Server 400/403/404/409 messages are calm and specific, so they are shown
 * as-is; transport and 5xx failures fall back to `fallback`.
 */
export function describeActionError(error: unknown, fallback = "Couldn't complete that action. Try again."): string {
  if (!(error instanceof ApiError)) return fallback;
  if (error.isConnectivityError) {
    return isOffline()
      ? "You're offline. Reconnect to continue."
      : "Can't reach Vimto right now. Try again in a moment.";
  }
  if (error.status === 429) return rateLimitMessage(error.retryAfterSecs);
  if (error.status === 400 || error.status === 403 || error.status === 404 || error.status === 409) {
    return error.message || fallback;
  }
  return fallback;
}

export interface LoadFailureCopy {
  tone: 'error' | 'neutral';
  overline: string;
  title: string;
  body: string;
}

export type LoadSubject = 'communities' | 'channels' | 'members' | 'community';

const LOAD_TITLES: Record<LoadSubject, string> = {
  communities: "We couldn't load your communities.",
  channels: "We couldn't load the channels.",
  members: "We couldn't load the members.",
  community: "We couldn't load this community.",
};

/** Screen/pane level load failures for the workspace. */
export function describeLoadFailure(error: unknown, subject: LoadSubject): LoadFailureCopy {
  if (error instanceof ApiError) {
    if (error.isConnectivityError) {
      return {
        tone: 'neutral',
        overline: 'Offline',
        title: isOffline() ? "You're offline" : "Can't reach Vimto right now",
        body: 'Check your connection and try again.',
      };
    }
    if (error.status === 403) {
      return {
        tone: 'error',
        overline: 'No access',
        title: "You don't have permission to view this.",
        body: 'Ask a community owner or admin for access.',
      };
    }
    if (error.status === 404) {
      return {
        tone: 'error',
        overline: 'Not found',
        title: 'This community is no longer available.',
        body: 'It may have been deleted, or your membership was removed.',
      };
    }
  }
  return {
    tone: 'error',
    overline: 'Error',
    title: LOAD_TITLES[subject],
    body: 'Something went wrong on our side. Try again.',
  };
}

// ==========================================================================
// Phase 3/4 — realtime, message history, sending, editing and tombstones
// ==========================================================================

export function describeMessagesLoadError(error: unknown): LoadFailureCopy {
  if (error instanceof ApiError) {
    if (error.isConnectivityError) {
      return {
        tone: 'neutral',
        overline: 'Offline',
        title: isOffline() ? "You're offline" : "Can't reach Vimto right now",
        body: 'Check your connection and try again.',
      };
    }
    if (error.status === 403) {
      return {
        tone: 'error',
        overline: 'No access',
        title: "You don't have permission to view this channel.",
        body: 'Ask a community owner or admin for access.',
      };
    }
    if (error.status === 404) {
      return {
        tone: 'error',
        overline: 'Not found',
        title: 'This channel is no longer available.',
        body: 'It may have been deleted, or your membership was removed.',
      };
    }
    if (error.status === 400) {
      return {
        tone: 'error',
        overline: 'Not a text channel',
        title: "This isn't a text channel.",
        body: error.message || 'Choose a text channel to read messages.',
      };
    }
  }
  return {
    tone: 'error',
    overline: 'Error',
    title: "We couldn't load messages.",
    body: 'Something went wrong on our side. Try again.',
  };
}

/** Rate-limited send copy with the Retry-After countdown reuse. */
export function sendRateLimitMessage(remainingSeconds?: number | null): string {
  if (typeof remainingSeconds === 'number' && Number.isFinite(remainingSeconds) && remainingSeconds > 0) {
    return `You're sending messages too quickly. Try again in ${formatRetryAfter(remainingSeconds)}.`;
  }
  return "You're sending messages too quickly. Try again in a moment.";
}

export interface MessageActionErrorCopy {
  tone: 'danger' | 'warning';
  icon: 'wifi-off' | 'triangle-alert' | 'clock';
  message: string;
  cooldownSecs: number | null;
  channelGone: boolean;
  messageDeleted: boolean;
}

function connectivityMessageError(kind: 'send' | 'edit' = 'send'): MessageActionErrorCopy {
  const offline = isOffline();
  return {
    tone: 'danger',
    icon: offline ? 'wifi-off' : 'triangle-alert',
    message: offline
      ? kind === 'send'
        ? "You're offline. Reconnect to send messages."
        : "You're offline. Reconnect to continue."
      : "Can't reach Vimto right now. Try again in a moment.",
    cooldownSecs: null,
    channelGone: false,
    messageDeleted: false,
  };
}

/** Send-message failures (F-04): draft is preserved and the alert stays inline. */
export function describeSendMessageError(error: unknown): MessageActionErrorCopy {
  if (!(error instanceof ApiError)) {
    return {
      tone: 'danger',
      icon: 'triangle-alert',
      message: 'Something went wrong on our side. Try again.',
      cooldownSecs: null,
      channelGone: false,
      messageDeleted: false,
    };
  }
  if (error.isConnectivityError) return connectivityMessageError();
  switch (error.status) {
    case 429:
      return {
        tone: 'warning',
        icon: 'clock',
        message: sendRateLimitMessage(error.retryAfterSecs),
        cooldownSecs: error.retryAfterSecs !== null && error.retryAfterSecs > 0 ? error.retryAfterSecs : null,
        channelGone: false,
        messageDeleted: false,
      };
    case 404:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: 'This channel is no longer available.',
        cooldownSecs: null,
        channelGone: true,
        messageDeleted: false,
      };
    case 403:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: error.message || "You don't have permission to send messages in this channel.",
        cooldownSecs: null,
        channelGone: false,
        messageDeleted: false,
      };
    case 400:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: error.message || 'Check your message and try again.',
        cooldownSecs: null,
        channelGone: false,
        messageDeleted: false,
      };
    default:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: 'Something went wrong on our side. Try again.',
        cooldownSecs: null,
        channelGone: false,
        messageDeleted: false,
      };
  }
}

/** Edit-message failures; 409 means the row was tombstoned meanwhile. */
export function describeEditMessageError(error: unknown): MessageActionErrorCopy {
  if (!(error instanceof ApiError)) {
    return {
      tone: 'danger',
      icon: 'triangle-alert',
      message: "Couldn't save the message. Try again.",
      cooldownSecs: null,
      channelGone: false,
      messageDeleted: false,
    };
  }
  if (error.isConnectivityError) return connectivityMessageError('edit');
  switch (error.status) {
    case 409:
      return {
        tone: 'warning',
        icon: 'triangle-alert',
        message: 'This message has been deleted.',
        cooldownSecs: null,
        channelGone: false,
        messageDeleted: true,
      };
    case 429:
      return {
        tone: 'warning',
        icon: 'clock',
        message: rateLimitMessage(error.retryAfterSecs),
        cooldownSecs: error.retryAfterSecs,
        channelGone: false,
        messageDeleted: false,
      };
    case 404:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: 'This message is no longer available.',
        cooldownSecs: null,
        channelGone: false,
        messageDeleted: true,
      };
    case 403:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: error.message || "You don't have permission to edit this message.",
        cooldownSecs: null,
        channelGone: false,
        messageDeleted: false,
      };
    case 400:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: error.message || 'Check the message and try again.',
        cooldownSecs: null,
        channelGone: false,
        messageDeleted: false,
      };
    default:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: "Couldn't save the message. Try again.",
        cooldownSecs: null,
        channelGone: false,
        messageDeleted: false,
      };
  }
}

export function describeDeleteMessageError(error: unknown): string {
  if (!(error instanceof ApiError)) return "Couldn't delete the message. Try again.";
  if (error.isConnectivityError) {
    return isOffline()
      ? "You're offline. Reconnect to continue."
      : "Can't reach Vimto right now. Try again in a moment.";
  }
  if (error.status === 429) return rateLimitMessage(error.retryAfterSecs);
  if (error.status === 400 || error.status === 403 || error.status === 404 || error.status === 409) {
    return error.message || "Couldn't delete the message. Try again.";
  }
  return "Couldn't delete the message. Try again.";
}

// ==========================================================================
// Phase 5 — friends, requests, blocks and user search
// ==========================================================================

function friendsOfflineMessage(): string {
  return isOffline() ? "You're offline. Reconnect to manage friends." : "Can't reach Vimto right now. Try again in a moment.";
}

export interface AddFriendErrorCopy {
  tone: 'danger' | 'warning';
  icon: 'wifi-off' | 'triangle-alert' | 'clock';
  message: string;
  cooldownSecs: number | null;
}

/** Add-friend search result failures (POST /v1/friends/requests). */
export function describeAddFriendError(error: unknown, username: string): AddFriendErrorCopy {
  if (!(error instanceof ApiError)) {
    return { tone: 'danger', icon: 'triangle-alert', message: 'Something went wrong on our side. Try again.', cooldownSecs: null };
  }
  if (error.isConnectivityError) {
    return {
      tone: 'danger',
      icon: isOffline() ? 'wifi-off' : 'triangle-alert',
      message: isOffline() ? "You're offline. Reconnect to send a friend request." : "Can't reach Vimto right now. Try again in a moment.",
      cooldownSecs: null,
    };
  }
  switch (error.status) {
    case 429:
      return {
        tone: 'warning',
        icon: 'clock',
        message: rateLimitMessage(error.retryAfterSecs),
        cooldownSecs: error.retryAfterSecs !== null && error.retryAfterSecs > 0 ? error.retryAfterSecs : null,
      };
    case 400:
      if ((error.message || '').toLowerCase().includes('self')) {
        return { tone: 'danger', icon: 'triangle-alert', message: "You can't add yourself.", cooldownSecs: null };
      }
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: error.message || 'Check the username and try again.',
        cooldownSecs: null,
      };
    case 404:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: 'No Vimto user with that username.',
        cooldownSecs: null,
      };
    case 403:
      return {
        tone: 'danger',
        icon: 'triangle-alert',
        message: "You can't send a friend request to this user.",
        cooldownSecs: null,
      };
    case 409: {
      const raw = (error.message || '').toLowerCase();
      let message: string;
      if (raw.includes('already friends')) message = `You're already friends with @${username}.`;
      else if (raw.includes('already sent you')) message = `@${username} already sent you a friend request — check Requests.`;
      else if (raw.includes('already sent')) message = `You've already sent a request to @${username}.`;
      else message = error.message || 'That request conflicts with an existing friendship or request.';
      return { tone: 'warning', icon: 'triangle-alert', message, cooldownSecs: null };
    }
    default:
      return { tone: 'danger', icon: 'triangle-alert', message: 'Something went wrong on our side. Try again.', cooldownSecs: null };
  }
}

export interface FriendActionErrorCopy {
  message: string;
  /** True when the lists should be refetched (stale request/relationship). */
  stale: boolean;
}

/** Accept/decline failures: 404/409 mean the request is gone; 403 blocked/not allowed. */
export function describeFriendRequestActionError(error: unknown): FriendActionErrorCopy {
  if (!(error instanceof ApiError)) {
    return { message: "Couldn't update that request. Try again.", stale: false };
  }
  if (error.isConnectivityError) return { message: friendsOfflineMessage(), stale: false };
  switch (error.status) {
    case 404:
    case 409:
      return { message: 'That request is no longer available.', stale: true };
    case 403: {
      const raw = error.message || '';
      if (raw.toLowerCase().includes('cannot accept')) {
        return { message: "You can't accept this request.", stale: true };
      }
      return { message: raw || "You can't respond to this request.", stale: false };
    }
    case 429:
      return { message: rateLimitMessage(error.retryAfterSecs), stale: false };
    case 400:
      return { message: error.message || "Couldn't update that request. Try again.", stale: false };
    default:
      return { message: "Couldn't update that request. Try again.", stale: false };
  }
}

/** Remove friend / block / unblock failures. */
export function describeFriendActionError(error: unknown, fallback = "Couldn't complete that action. Try again."): string {
  if (!(error instanceof ApiError)) return fallback;
  if (error.isConnectivityError) return friendsOfflineMessage();
  if (error.status === 429) return rateLimitMessage(error.retryAfterSecs);
  if (error.status === 400 || error.status === 403 || error.status === 404 || error.status === 409) {
    const raw = error.message || '';
    if (error.status === 404 && raw.toLowerCase().includes('friendship not found')) {
      return 'That friendship is no longer there.';
    }
    return raw || fallback;
  }
  return fallback;
}

export type FriendsLoadSubject = 'friends' | 'requests' | 'blocks' | 'search';

const FRIENDS_LOAD_TITLES: Record<FriendsLoadSubject, string> = {
  friends: "We couldn't load your friends.",
  requests: "We couldn't load friend requests.",
  blocks: "We couldn't load blocked users.",
  search: "We couldn't search for people.",
};

export function describeFriendsLoadFailure(error: unknown, subject: FriendsLoadSubject): LoadFailureCopy {
  if (error instanceof ApiError) {
    if (error.isConnectivityError) {
      return {
        tone: 'neutral',
        overline: 'Offline',
        title: isOffline() ? "You're offline" : "Can't reach Vimto right now",
        body: 'Check your connection and try again.',
      };
    }
    if (error.status === 429) {
      return {
        tone: 'neutral',
        overline: 'Rate limited',
        title: rateLimitMessage(error.retryAfterSecs),
        body: 'Wait a moment before trying again.',
      };
    }
    if (error.status === 404 && subject === 'blocks') {
      return {
        tone: 'error',
        overline: 'Unavailable',
        title: "Blocked list isn't available right now.",
        body: "The server didn't return your blocked users. Try again in a moment.",
      };
    }
    if (error.status === 404) {
      return {
        tone: 'error',
        overline: 'Unavailable',
        title: FRIENDS_LOAD_TITLES[subject],
        body: 'This server may not support friends yet. Try again in a moment.',
      };
    }
    if (error.status === 400) {
      return {
        tone: 'error',
        overline: 'Check your search',
        title: FRIENDS_LOAD_TITLES[subject],
        body: error.message || 'Check the username and try again.',
      };
    }
  }
  return {
    tone: 'error',
    overline: 'Error',
    title: FRIENDS_LOAD_TITLES[subject],
    body: 'Something went wrong on our side. Try again.',
  };
}
