// Compact Profile editor (Phase 1 placeholder for Settings → Profile).
// PATCH /v1/users/me sends only changed fields; clearing bio / avatar_url sends
// explicit null. Client validation mirrors the server (display_name 1–64,
// bio ≤ 280, avatar_url ≤ 512 http/https). Success is announced via role=status.

import { useEffect, useRef, useState, type FormEvent } from 'react';
import { ApiError } from '../../lib/api';
import type { ProfilePatch, PublicUser } from '../../lib/auth-api';
import { Alert } from '../../components/Alert';
import { Button } from '../../components/Button';
import { TextField, TextareaField } from '../../components/TextField';
import { describeProfileError } from '../auth/error-copy';
import { focusOnNextFrame } from '../auth/focus';
import { AVATAR_URL_MAX, BIO_MAX, validateAvatarUrl, validateBio, validateDisplayName } from '../auth/validation';

interface ProfileEditorProps {
  user: PublicUser;
  onSave: (patch: ProfilePatch) => Promise<PublicUser>;
  /** Renders inside a dialog (no outer leaf styling or duplicate heading). */
  embedded?: boolean;
}

interface ProfileErrors {
  displayName?: string | undefined;
  bio?: string | undefined;
  avatarUrl?: string | undefined;
}

export function ProfileEditor({ user, onSave, embedded = false }: ProfileEditorProps) {
  const [displayName, setDisplayName] = useState(user.display_name);
  const [bio, setBio] = useState(user.bio ?? '');
  const [avatarUrl, setAvatarUrl] = useState(user.avatar_url ?? '');
  const [errors, setErrors] = useState<ProfileErrors>({});
  const [alert, setAlert] = useState<{ message: string } | null>(null);
  const [saved, setSaved] = useState(false);
  const [saving, setSaving] = useState(false);

  const displayNameRef = useRef<HTMLInputElement | null>(null);
  const bioRef = useRef<HTMLTextAreaElement | null>(null);
  const avatarUrlRef = useRef<HTMLInputElement | null>(null);
  const alertRef = useRef<HTMLDivElement | null>(null);
  const focusAlertNext = useRef(false);

  // Sync with the authoritative user returned by the server (initial load and
  // after each successful PATCH). Fields are kept read-only while saving.
  useEffect(() => {
    setDisplayName(user.display_name);
    setBio(user.bio ?? '');
    setAvatarUrl(user.avatar_url ?? '');
    setErrors({});
  }, [user.id, user.display_name, user.bio, user.avatar_url]);

  useEffect(() => {
    if (focusAlertNext.current && alert) {
      focusAlertNext.current = false;
      focusOnNextFrame(alertRef.current);
    }
  }, [alert]);

  const normalizedDisplayName = displayName.trim();
  const normalizedBio = bio.trim();
  const normalizedAvatarUrl = avatarUrl.trim();

  const dirty =
    normalizedDisplayName !== user.display_name ||
    normalizedBio !== (user.bio ?? '') ||
    normalizedAvatarUrl !== (user.avatar_url ?? '');

  function discardChanges(): void {
    setDisplayName(user.display_name);
    setBio(user.bio ?? '');
    setAvatarUrl(user.avatar_url ?? '');
    setErrors({});
    setAlert(null);
    setSaved(false);
  }

  function handleDisplayNameChange(next: string): void {
    setDisplayName(next);
    setSaved(false);
    if (alert) setAlert(null);
    if (errors.displayName) setErrors((prev) => ({ ...prev, displayName: validateDisplayName(next) }));
  }

  function handleBioChange(next: string): void {
    setBio(next);
    setSaved(false);
    if (alert) setAlert(null);
    if (errors.bio) setErrors((prev) => ({ ...prev, bio: validateBio(next) }));
  }

  function handleAvatarUrlChange(next: string): void {
    setAvatarUrl(next);
    setSaved(false);
    if (alert) setAlert(null);
    if (errors.avatarUrl) setErrors((prev) => ({ ...prev, avatarUrl: validateAvatarUrl(next) }));
  }

  async function handleSubmit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (saving) return;

    const nextErrors: ProfileErrors = {
      displayName: validateDisplayName(displayName),
      bio: validateBio(bio),
      avatarUrl: validateAvatarUrl(avatarUrl),
    };
    setErrors(nextErrors);
    if (nextErrors.displayName || nextErrors.bio || nextErrors.avatarUrl) {
      // Defer one frame so aria-invalid / aria-describedby are committed before focus lands.
      focusOnNextFrame(
        nextErrors.displayName ? displayNameRef.current : nextErrors.bio ? bioRef.current : avatarUrlRef.current,
      );
      return;
    }

    // PATCH semantics: omit unchanged fields; explicit null clears bio / avatar_url.
    const patch: ProfilePatch = {};
    if (normalizedDisplayName !== user.display_name) patch.display_name = normalizedDisplayName;
    if (normalizedBio !== (user.bio ?? '')) patch.bio = normalizedBio.length === 0 ? null : normalizedBio;
    if (normalizedAvatarUrl !== (user.avatar_url ?? '')) {
      patch.avatar_url = normalizedAvatarUrl.length === 0 ? null : normalizedAvatarUrl;
    }
    if (Object.keys(patch).length === 0) return;

    setSaving(true);
    setAlert(null);
    setSaved(false);

    try {
      await onSave(patch);
      setSaved(true);
    } catch (error) {
      if (error instanceof ApiError && error.code === 'SESSION_EXPIRED') {
        // authedRequest already signed the user out; the provider now shows Login.
        return;
      }
      focusAlertNext.current = true;
      setAlert({ message: describeProfileError(error) });
    } finally {
      setSaving(false);
    }
  }

  const form = (
    <form className="form" onSubmit={handleSubmit} noValidate aria-busy={saving || undefined}>
        {saved ? (
          <Alert tone="success" icon="check" role="status" className="alert--band">
            <p>Profile updated.</p>
          </Alert>
        ) : null}

        {alert ? (
          <Alert tone="danger" icon="triangle-alert" alertRef={alertRef} tabIndex={-1} className="alert--band">
            <p>{alert.message}</p>
          </Alert>
        ) : null}

        <TextField
          label="Display name"
          name="display_name"
          index="01"
          value={displayName}
          onChange={handleDisplayNameChange}
          onBlur={(value) => setErrors((prev) => ({ ...prev, displayName: validateDisplayName(value) }))}
          error={errors.displayName}
          required
          helperText="The name shown in chats."
          autoComplete="nickname"
          readOnly={saving}
          inputRef={displayNameRef}
        />

        <TextareaField
          label="Bio"
          name="bio"
          index="02"
          value={bio}
          onChange={handleBioChange}
          onBlur={(value) => setErrors((prev) => ({ ...prev, bio: validateBio(value) }))}
          error={errors.bio}
          helperText="Optional. A short note about you."
          placeholder="Tell people a little about yourself."
          maxLength={BIO_MAX}
          showCounter
          rows={3}
          readOnly={saving}
          textareaRef={bioRef}
        />

        <TextField
          label="Avatar URL"
          name="avatar_url"
          index="03"
          type="url"
          value={avatarUrl}
          onChange={handleAvatarUrlChange}
          onBlur={(value) => setErrors((prev) => ({ ...prev, avatarUrl: validateAvatarUrl(value) }))}
          error={errors.avatarUrl}
          helperText={`Optional. A direct image link (http or https, up to ${AVATAR_URL_MAX} characters).`}
          placeholder="https://…"
          inputMode="url"
          autoComplete="url"
          autoCapitalize="none"
          autoCorrect="off"
          spellCheck={false}
          readOnly={saving}
          inputRef={avatarUrlRef}
        />

        <div className="profile-leaf__actions">
          <Button
            type="submit"
            variant="primary"
            size="md"
            loading={saving}
            loadingLabel="Saving changes…"
            disabled={!dirty}
            className="profile-leaf__save"
          >
            Save changes
          </Button>
          <Button type="button" variant="ghost" size="md" disabled={!dirty || saving} onClick={discardChanges}>
            Discard changes
          </Button>
        </div>
      </form>
  );

  if (embedded) {
    return (
      <div className="profile-editor">
        <p className="profile-leaf__hint">
          Signed in as <span className="profile-leaf__handle">@{user.username}</span>. Usernames can’t be changed in
          this release.
        </p>
        {form}
      </div>
    );
  }

  return (
    <section className="leaf profile-leaf" aria-labelledby="profile-title">
      <header className="leaf__head">
        <p className="profile-leaf__overline type-overline">Profile · 01</p>
        <h2 id="profile-title" className="profile-leaf__title">
          Profile
        </h2>
        <p className="profile-leaf__hint">
          Signed in as <span className="profile-leaf__handle">@{user.username}</span>. Usernames can’t be changed in
          this release.
        </p>
      </header>
      {form}
    </section>
  );
}
