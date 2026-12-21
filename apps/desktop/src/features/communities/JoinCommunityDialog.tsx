// Join a community by invite code (F-03 / O1).
// Code input: mono stamp box (auto-uppercased, whitespace stripped, case
// insensitive), helper copy, inline 404 field error, 409 warning that refreshes
// the list, and a Retry-After aware 429 countdown that disables Join until the
// window elapses. On success the workspace selects the joined community.

import { useEffect, useLayoutEffect, useRef, useState, type FormEvent } from 'react';
import { ApiError } from '../../lib/api';
import type { Community } from '../../lib/communities-api';
import { Alert } from '../../components/Alert';
import { Button } from '../../components/Button';
import { Dialog } from '../../components/Dialog';
import { TextField } from '../../components/TextField';
import {
  describeJoinError,
  isSessionExpiredError,
  rateLimitMessage,
  type JoinErrorCopy,
} from '../auth/error-copy';
import { focusOnNextFrame } from '../auth/focus';
import { normalizeInviteCode } from './validation';

export interface JoinCommunityDialogProps {
  open: boolean;
  onClose: () => void;
  onJoin: (inviteCode: string) => Promise<Community>;
  onJoined: (community: Community) => void;
  /** Refreshes the communities list after a 409 "Already a member". */
  onAlreadyMember: () => Promise<void>;
}

export function JoinCommunityDialog({
  open,
  onClose,
  onJoin,
  onJoined,
  onAlreadyMember,
}: JoinCommunityDialogProps) {
  const [code, setCode] = useState('');
  const [fieldError, setFieldError] = useState<string | undefined>(undefined);
  const [alert, setAlert] = useState<JoinErrorCopy | null>(null);
  const [alreadyMember, setAlreadyMember] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [cooldownUntil, setCooldownUntil] = useState<number | null>(null);
  const [now, setNow] = useState<number>(() => Date.now());

  const inputRef = useRef<HTMLInputElement | null>(null);
  const focusAlertNext = useRef(false);
  const alertRef = useRef<HTMLDivElement | null>(null);

  useLayoutEffect(() => {
    if (!open) return;
    setCode('');
    setFieldError(undefined);
    setAlert(null);
    setAlreadyMember(false);
    setSubmitting(false);
    setCooldownUntil(null);
    setNow(Date.now());
  }, [open]);

  useEffect(() => {
    if (focusAlertNext.current && alert && alert.kind === 'form') {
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
    setCooldownUntil(null);
    setAlert((current) => (current && current.icon === 'clock' ? null : current));
    focusOnNextFrame(inputRef.current);
  }, [cooldownUntil, cooldownRemaining]);

  const displayAlert: JoinErrorCopy | null =
    alert && alert.icon === 'clock' && cooldownRemaining > 0
      ? { ...alert, message: rateLimitMessage(cooldownRemaining) }
      : alert;

  const joinDisabled = code.length === 0 || (cooldownActive && cooldownRemaining > 0);

  function handleCodeChange(next: string): void {
    const normalized = normalizeInviteCode(next);
    setCode(normalized);
    if (fieldError) setFieldError(undefined);
    if (alert && alert.icon !== 'clock') setAlert(null);
    if (alreadyMember) setAlreadyMember(false);
  }

  async function handleSubmit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (submitting) return;
    if (cooldownUntil !== null && cooldownRemaining > 0) return;
    if (code.length === 0) {
      setFieldError('Enter an invite code.');
      focusOnNextFrame(inputRef.current);
      return;
    }

    setSubmitting(true);
    setFieldError(undefined);
    setAlert(null);
    setAlreadyMember(false);

    try {
      const joined = await onJoin(code);
      onJoined(joined);
    } catch (error) {
      if (isSessionExpiredError(error)) return;
      const copy = describeJoinError(error);
      if (error instanceof ApiError && error.status === 429) {
        setNow(Date.now());
        setCooldownUntil(
          error.retryAfterSecs !== null && error.retryAfterSecs > 0 ? Date.now() + error.retryAfterSecs * 1000 : null,
        );
      }
      if (copy.kind === 'field') {
        setFieldError(copy.message);
        focusOnNextFrame(inputRef.current);
      } else if (copy.kind === 'already-member') {
        setAlreadyMember(true);
        setAlert(copy);
        focusAlertNext.current = true;
        // Refresh the list so the existing community is present when the user closes.
        void onAlreadyMember();
      } else {
        setAlert(copy);
        focusAlertNext.current = true;
      }
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <Dialog
      open={open}
      onClose={onClose}
      title="Join a community"
      overline="Invitation"
      size="sm"
      busy={submitting}
      initialFocusRef={inputRef}
    >
      <form className="form dialog-form" onSubmit={handleSubmit} noValidate aria-busy={submitting || undefined}>
        {displayAlert && displayAlert.kind !== 'already-member' ? (
          <Alert tone={displayAlert.tone} icon={displayAlert.icon} alertRef={alertRef} tabIndex={-1}>
            <p>{displayAlert.message}</p>
          </Alert>
        ) : null}

        {alreadyMember && displayAlert ? (
          <Alert tone="warning" icon="triangle-alert" alertRef={alertRef} tabIndex={-1}>
            <p>{displayAlert.message}</p>
            <p>It’s already in your communities list. Refresh the list, close this dialog and open it there.</p>
          </Alert>
        ) : null}

        <TextField
          label="Invite code"
          name="invite_code"
          index="01"
          variant="code"
          value={code}
          onChange={handleCodeChange}
          error={fieldError}
          helperText="Enter the invite code you were given."
          placeholder="e.g. VIMT7K2Q"
          required
          readOnly={submitting}
          autoComplete="off"
          autoCapitalize="characters"
          autoCorrect="off"
          spellCheck={false}
          inputRef={inputRef}
        />

        <div className="dialog-actions">
          {alreadyMember ? (
            <Button
              type="button"
              variant="secondary"
              size="md"
              onClick={() => {
                onClose();
              }}
            >
              Close and view list
            </Button>
          ) : (
            <Button type="button" variant="ghost" size="md" disabled={submitting} onClick={onClose}>
              Cancel
            </Button>
          )}
          {alreadyMember ? null : (
            <Button
              type="submit"
              variant="primary"
              size="md"
              iconLeft="log-in"
              loading={submitting}
              loadingLabel="Joining…"
              disabled={joinDisabled}
            >
              Join
            </Button>
          )}
        </div>
      </form>
    </Dialog>
  );
}
