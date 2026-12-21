// Register form (Create Account tab). Invite-only account creation:
// - Invite code, Username, Display name, Password (all required).
// - 403 → field error on Invite code; 409 → field error on Username plus a
//   "Log in instead" link; 429 → Retry-After countdown; 400/5xx/network → form alert.
// - Client validation mirrors the server rules and focuses the first invalid field.
// - On 201 the provider signs in immediately; if that fails we return to Login
//   with the username prefilled and an "Account created" notice.

import { useEffect, useRef, useState, type FormEvent, type RefObject } from 'react';
import { ApiError } from '../../lib/api';
import type { RegisterInput } from '../../lib/auth-api';
import { Alert } from '../../components/Alert';
import { Button } from '../../components/Button';
import { TextField } from '../../components/TextField';
import type { RegisterResult } from './AuthProvider';
import { describeRegisterError, rateLimitMessage, type RegisterErrorCopy } from './error-copy';
import { focusOnNextFrame, prefersInitialFieldFocus } from './focus';
import {
  normalizeUsername,
  validateDisplayName,
  validatePassword,
  validateRegistrationCode,
  validateUsername,
} from './validation';

interface RegisterFormProps {
  headingRef: RefObject<HTMLHeadingElement | null>;
  onRegister: (input: RegisterInput) => Promise<RegisterResult>;
  onSwitchToLogin: (prefillUsername?: string) => void;
  onBusyChange?: (busy: boolean) => void;
}

interface RegisterErrors {
  code?: string | undefined;
  username?: string | undefined;
  displayName?: string | undefined;
  password?: string | undefined;
}

const EMPTY_ERRORS: RegisterErrors = {};

export function RegisterForm({ headingRef, onRegister, onSwitchToLogin, onBusyChange }: RegisterFormProps) {
  const [code, setCode] = useState('');
  const [username, setUsername] = useState('');
  const [displayName, setDisplayName] = useState('');
  const [password, setPassword] = useState('');
  const [errors, setErrors] = useState<RegisterErrors>(EMPTY_ERRORS);
  const [alert, setAlert] = useState<RegisterErrorCopy | null>(null);
  const [usernameTaken, setUsernameTaken] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [cooldownUntil, setCooldownUntil] = useState<number | null>(null);
  const [now, setNow] = useState<number>(() => Date.now());

  const codeRef = useRef<HTMLInputElement | null>(null);
  const usernameRef = useRef<HTMLInputElement | null>(null);
  const displayNameRef = useRef<HTMLInputElement | null>(null);
  const passwordRef = useRef<HTMLInputElement | null>(null);
  const submitRef = useRef<HTMLButtonElement | null>(null);
  const alertRef = useRef<HTMLDivElement | null>(null);
  const focusAlertNext = useRef(false);

  useEffect(() => {
    onBusyChange?.(submitting);
  }, [submitting, onBusyChange]);

  // Initial focus: desktop → Invite code; touch viewports → the shared heading.
  useEffect(() => {
    if (prefersInitialFieldFocus()) codeRef.current?.focus();
    else headingRef.current?.focus();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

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

  useEffect(() => {
    if (cooldownUntil === null || cooldownRemaining > 0) return;
    const alertHadFocus = alertRef.current !== null && document.activeElement === alertRef.current;
    setCooldownUntil(null);
    setAlert((current) => (current && current.icon === 'clock' ? null : current));
    if (alertHadFocus) focusOnNextFrame(submitRef.current);
  }, [cooldownUntil, cooldownRemaining]);

  const displayAlert =
    alert && alert.field === undefined
      ? alert.icon === 'clock' && cooldownRemaining > 0
        ? { ...alert, message: rateLimitMessage(cooldownRemaining) }
        : alert
      : null;

  const submitDisabled = cooldownActive && cooldownRemaining > 0;

  function clearTransientAlert(): void {
    if (alert && alert.icon !== 'clock') setAlert(null);
  }

  function handleCodeChange(next: string): void {
    const normalized = next.toUpperCase();
    setCode(normalized);
    if (errors.code) setErrors((prev) => ({ ...prev, code: validateRegistrationCode(normalized) }));
    clearTransientAlert();
  }

  function handleUsernameChange(next: string): void {
    const normalized = next.toLowerCase();
    setUsername(normalized);
    setUsernameTaken(false);
    if (errors.username) {
      setErrors((prev) => ({ ...prev, username: validateUsername(normalized) }));
    }
    clearTransientAlert();
  }

  function handleDisplayNameChange(next: string): void {
    setDisplayName(next);
    if (errors.displayName) {
      setErrors((prev) => ({ ...prev, displayName: validateDisplayName(next) }));
    }
    clearTransientAlert();
  }

  function handlePasswordChange(next: string): void {
    setPassword(next);
    if (errors.password) {
      setErrors((prev) => ({ ...prev, password: validatePassword(next) }));
    }
    clearTransientAlert();
  }

  function focusFirstInvalid(next: RegisterErrors): void {
    if (next.code) focusOnNextFrame(codeRef.current);
    else if (next.username) focusOnNextFrame(usernameRef.current);
    else if (next.displayName) focusOnNextFrame(displayNameRef.current);
    else if (next.password) focusOnNextFrame(passwordRef.current);
  }

  async function handleSubmit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (submitting) return;
    if (cooldownUntil !== null && cooldownRemaining > 0) {
      focusOnNextFrame(alertRef.current);
      return;
    }

    const nextErrors: RegisterErrors = {
      code: validateRegistrationCode(code),
      username: validateUsername(username),
      displayName: validateDisplayName(displayName),
      password: validatePassword(password),
    };
    setErrors(nextErrors);
    if (nextErrors.code || nextErrors.username || nextErrors.displayName || nextErrors.password) {
      focusFirstInvalid(nextErrors);
      return;
    }

    setSubmitting(true);
    setAlert(null);

    try {
      const result = await onRegister({
        username,
        display_name: displayName,
        password,
        registration_code: code,
      });
      if (!result.autoSignedIn) {
        onSwitchToLogin(normalizeUsername(username));
      }
    } catch (error) {
      const copy = describeRegisterError(error);
      if (error instanceof ApiError && error.status === 429) {
        setNow(Date.now());
        setCooldownUntil(
          error.retryAfterSecs !== null && error.retryAfterSecs > 0
            ? Date.now() + error.retryAfterSecs * 1000
            : null,
        );
      }

      if (copy.field === 'registration_code') {
        setErrors((prev) => ({ ...prev, code: copy.message }));
        setAlert(null);
        focusOnNextFrame(codeRef.current);
      } else if (copy.field === 'username') {
        setErrors((prev) => ({ ...prev, username: copy.message }));
        setUsernameTaken(true);
        setAlert(null);
        focusOnNextFrame(usernameRef.current);
      } else {
        focusAlertNext.current = true;
        setAlert(copy);
      }
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <form className="form auth-form" onSubmit={handleSubmit} noValidate aria-busy={submitting || undefined}>
      {displayAlert ? (
        <Alert tone={displayAlert.tone} icon={displayAlert.icon} alertRef={alertRef} tabIndex={-1}>
          <p>{displayAlert.message}</p>
        </Alert>
      ) : null}

      <TextField
        label="Registration code"
        name="registration_code"
        variant="code"
        value={code}
        onChange={handleCodeChange}
        onBlur={(value) => setErrors((prev) => ({ ...prev, code: validateRegistrationCode(value) }))}
        error={errors.code}
        required
        helperText="Ask the person who invited you for a code."
        placeholder="VMT-XXXX-XXXX"
        autoComplete="off"
        autoCapitalize="characters"
        autoCorrect="off"
        spellCheck={false}
        readOnly={submitting}
        inputRef={codeRef}
      />

      <div className="field-group">
        <TextField
          label="Username"
          name="username"
          value={username}
          onChange={handleUsernameChange}
          onBlur={(value) => setErrors((prev) => ({ ...prev, username: validateUsername(value) }))}
          error={errors.username}
          required
          helperText="3–32 characters. Lowercase letters, numbers, periods, and underscores. This is how friends find you."
          placeholder="e.g. alex_v"
          autoComplete="username"
          autoCapitalize="none"
          autoCorrect="off"
          spellCheck={false}
          readOnly={submitting}
          inputRef={usernameRef}
        />
        {usernameTaken ? (
          <p className="field-followup">
            Already yours?{' '}
            <button
              type="button"
              className="link-button"
              disabled={submitting}
              onClick={() => onSwitchToLogin(normalizeUsername(username))}
            >
              Log in instead
            </button>
          </p>
        ) : null}
      </div>

      <TextField
        label="Display name"
        name="display_name"
        value={displayName}
        onChange={handleDisplayNameChange}
        onBlur={(value) => setErrors((prev) => ({ ...prev, displayName: validateDisplayName(value) }))}
        error={errors.displayName}
        required
        helperText="The name shown in chats. You can change it later."
        placeholder="e.g. Alex"
        autoComplete="nickname"
        readOnly={submitting}
        inputRef={displayNameRef}
      />

      <TextField
        label="Password"
        name="password"
        type="password"
        value={password}
        onChange={handlePasswordChange}
        onBlur={(value) => setErrors((prev) => ({ ...prev, password: validatePassword(value) }))}
        error={errors.password}
        required
        helperText="At least 8 characters. Up to 128."
        autoComplete="new-password"
        readOnly={submitting}
        inputRef={passwordRef}
      />

      <Button
        type="submit"
        size="lg"
        fullWidth
        buttonRef={submitRef}
        loading={submitting}
        loadingLabel="Creating account…"
        disabled={submitDisabled}
      >
        Create Account
      </Button>
    </form>
  );
}
