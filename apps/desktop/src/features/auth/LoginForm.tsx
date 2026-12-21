// Login screen (A2). Controlled form with:
// - inline blur/submit validation, errors tied via aria-invalid + aria-describedby
// - form-level alert for server/network errors (role="alert"), focus moved to the
//   alert for form-level errors and back to Password for wrong credentials
// - Retry-After-aware 429 countdown that disables submit until the timer ends
// - no "remember me"; the session always persists via the secure store adapter

import { useEffect, useRef, useState, type FormEvent } from 'react';
import { ApiError } from '../../lib/api';
import type { LoginInput } from '../../lib/auth-api';
import { Alert } from '../../components/Alert';
import { Button } from '../../components/Button';
import { CordialDrop } from '../../components/CordialMotifs';
import { TextField } from '../../components/TextField';
import type { AuthNotice } from './AuthProvider';
import { describeLoginError, rateLimitMessage, type AlertCopy } from './error-copy';
import { focusOnNextFrame, prefersInitialFieldFocus } from './focus';
import { validateLoginPassword, validateLoginUsername } from './validation';

interface LoginFormProps {
  notice: AuthNotice | null;
  initialUsername: string;
  onLogin: (input: LoginInput) => Promise<void>;
  onClearNotice: () => void;
  onSwitchToRegister: () => void;
}

interface LoginErrors {
  username?: string | undefined;
  password?: string | undefined;
}

const NOTICE_ICON = {
  success: 'check',
  warning: 'clock',
  info: 'info',
} as const;

export function LoginForm({
  notice,
  initialUsername,
  onLogin,
  onClearNotice,
  onSwitchToRegister,
}: LoginFormProps) {
  const [username, setUsername] = useState(initialUsername);
  const [password, setPassword] = useState('');
  const [errors, setErrors] = useState<LoginErrors>({});
  const [alert, setAlert] = useState<AlertCopy | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const [cooldownUntil, setCooldownUntil] = useState<number | null>(null);
  const [now, setNow] = useState<number>(() => Date.now());

  const usernameRef = useRef<HTMLInputElement | null>(null);
  const passwordRef = useRef<HTMLInputElement | null>(null);
  const headingRef = useRef<HTMLHeadingElement | null>(null);
  const submitRef = useRef<HTMLButtonElement | null>(null);
  const alertRef = useRef<HTMLDivElement | null>(null);
  const focusAlertNext = useRef(false);
  const hadInitialUsername = useRef(initialUsername.trim().length > 0);

  // Initial focus: desktop → Username (or Password when prefilled after a
  // registration fallback); touch viewports → the heading, so the soft keyboard
  // never pops automatically and focus still lands inside the new view.
  useEffect(() => {
    if (!prefersInitialFieldFocus()) {
      headingRef.current?.focus();
      return;
    }
    (hadInitialUsername.current ? passwordRef.current : usernameRef.current)?.focus();
  }, []);

  // Announce and focus freshly rendered form-level alerts.
  useEffect(() => {
    if (focusAlertNext.current && alert) {
      focusAlertNext.current = false;
      focusOnNextFrame(alertRef.current);
    }
  }, [alert]);

  const cooldownActive = cooldownUntil !== null;
  const cooldownRemaining = cooldownUntil === null ? 0 : Math.max(0, Math.ceil((cooldownUntil - now) / 1000));

  useEffect(() => {
    if (cooldownUntil === null) return;
    const tick = (): void => setNow(Date.now());
    tick();
    const timer = window.setInterval(tick, 1000);
    return () => window.clearInterval(timer);
  }, [cooldownUntil]);

  // When the Retry-After window elapses, re-enable submit and clear the 429 alert.
  // If keyboard focus was on the alert being removed, move it to the submit button.
  useEffect(() => {
    if (cooldownUntil === null || cooldownRemaining > 0) return;
    const alertHadFocus = alertRef.current !== null && document.activeElement === alertRef.current;
    setCooldownUntil(null);
    setAlert((current) => (current && current.icon === 'clock' ? null : current));
    // Defer: the button is still disabled in the DOM until this update commits.
    if (alertHadFocus) focusOnNextFrame(submitRef.current);
  }, [cooldownUntil, cooldownRemaining]);

  const displayAlert: AlertCopy | null =
    alert && alert.icon === 'clock' && cooldownRemaining > 0
      ? { ...alert, message: rateLimitMessage(cooldownRemaining) }
      : alert;

  // Only a Retry-After cooldown uses the native disabled attribute; the
  // submitting state keeps the stamp filled via Button loading + aria-disabled.
  const submitDisabled = cooldownActive && cooldownRemaining > 0;

  function handleUsernameChange(next: string): void {
    setUsername(next);
    if (errors.username) setErrors((prev) => ({ ...prev, username: validateLoginUsername(next) }));
    if (alert && alert.icon !== 'clock') setAlert(null);
  }

  function handlePasswordChange(next: string): void {
    setPassword(next);
    if (errors.password) setErrors((prev) => ({ ...prev, password: validateLoginPassword(next) }));
    if (alert && alert.icon !== 'clock') setAlert(null);
  }

  function handleUsernameBlur(value: string): void {
    setErrors((prev) => ({ ...prev, username: validateLoginUsername(value) }));
  }

  function handlePasswordBlur(value: string): void {
    setErrors((prev) => ({ ...prev, password: validateLoginPassword(value) }));
  }

  async function handleSubmit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (submitting) return;
    if (cooldownUntil !== null && cooldownRemaining > 0) {
      focusOnNextFrame(alertRef.current);
      return;
    }

    const nextErrors: LoginErrors = {
      username: validateLoginUsername(username),
      password: validateLoginPassword(password),
    };
    setErrors(nextErrors);
    if (nextErrors.username || nextErrors.password) {
      // Defer one frame so aria-invalid / aria-describedby are committed before focus lands.
      focusOnNextFrame(nextErrors.username ? usernameRef.current : passwordRef.current);
      return;
    }

    setSubmitting(true);
    setAlert(null);
    onClearNotice();

    try {
      await onLogin({ username, password });
      // Success: the provider swaps to the authenticated shell and unmounts this form.
    } catch (error) {
      const copy = describeLoginError(error);
      if (error instanceof ApiError && error.status === 429) {
        setNow(Date.now());
        setCooldownUntil(
          error.retryAfterSecs !== null && error.retryAfterSecs > 0
            ? Date.now() + error.retryAfterSecs * 1000
            : null,
        );
      }
      setSubmitting(false);
      if (copy.focus === 'password') {
        setAlert(copy);
        focusOnNextFrame(passwordRef.current);
      } else {
        focusAlertNext.current = true;
        setAlert(copy);
      }
    }
  }

  return (
    <>
      <header className="slip-head">
        <div className="slip-head__meta">
          <p className="slip-overline type-overline">
            <CordialDrop className="slip-overline__drop" size={8} />
            Vimto Cordial Co. — Invitation No. 01
          </p>
          <span className="slip-stamp">Returning member</span>
        </div>
        <h1 id="login-title" className="slip-title" tabIndex={-1} ref={headingRef}>
          Welcome back
        </h1>
        <p className="slip-subtitle">Sign in to your private corner of Vimto.</p>
      </header>

      <form className="form" onSubmit={handleSubmit} noValidate aria-busy={submitting || undefined}>
        {notice ? (
          <Alert
            tone={notice.tone === 'success' ? 'success' : notice.tone === 'warning' ? 'warning' : 'info'}
            icon={NOTICE_ICON[notice.tone]}
            role="status"
          >
            <p>{notice.message}</p>
          </Alert>
        ) : null}

        {displayAlert ? (
          <Alert tone={displayAlert.tone} icon={displayAlert.icon} alertRef={alertRef} tabIndex={-1}>
            <p>{displayAlert.message}</p>
          </Alert>
        ) : null}

        <TextField
          label="Username"
          name="username"
          index="01"
          value={username}
          onChange={handleUsernameChange}
          onBlur={handleUsernameBlur}
          error={errors.username}
          required
          autoComplete="username"
          autoCapitalize="none"
          autoCorrect="off"
          spellCheck={false}
          placeholder="e.g. alex_v"
          readOnly={submitting}
          inputRef={usernameRef}
        />

        <TextField
          label="Password"
          name="password"
          index="02"
          type="password"
          value={password}
          onChange={handlePasswordChange}
          onBlur={handlePasswordBlur}
          error={errors.password}
          required
          autoComplete="current-password"
          readOnly={submitting}
          inputRef={passwordRef}
        />

        <Button
          type="submit"
          size="lg"
          fullWidth
          buttonRef={submitRef}
          loading={submitting}
          loadingLabel="Signing in…"
          disabled={submitDisabled}
        >
          Sign in
        </Button>
      </form>

      <p className="auth-switch">
        New to Vimto?{' '}
        <button type="button" className="link-button" onClick={onSwitchToRegister} disabled={submitting}>
          Create an account with a registration code.
        </button>
      </p>
    </>
  );
}
