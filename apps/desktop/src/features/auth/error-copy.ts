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
