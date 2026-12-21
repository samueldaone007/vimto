// Create a community: name (required, 1–64), optional description (≤ 512) and
// optional http(s) icon URL (≤ 512). The server creates the default `general`
// text channel and `lounge` voice channel; on success the workspace selects the
// new community and its first text channel.

import { useEffect, useLayoutEffect, useRef, useState, type FormEvent } from 'react';
import type { Community, CreateCommunityInput } from '../../lib/communities-api';
import { Alert } from '../../components/Alert';
import { Button } from '../../components/Button';
import { Dialog } from '../../components/Dialog';
import { TextField, TextareaField } from '../../components/TextField';
import { describeActionError, isSessionExpiredError } from '../auth/error-copy';
import { focusOnNextFrame } from '../auth/focus';
import { COMMUNITY_NAME_MAX, DESCRIPTION_MAX, ICON_URL_MAX, validateCommunityName, validateDescription, validateIconUrl } from './validation';

export interface CreateCommunityDialogProps {
  open: boolean;
  onClose: () => void;
  onCreate: (input: CreateCommunityInput) => Promise<Community>;
  onCreated: (community: Community) => void;
}

interface FieldErrors {
  name?: string | undefined;
  description?: string | undefined;
  iconUrl?: string | undefined;
}

export function CreateCommunityDialog({ open, onClose, onCreate, onCreated }: CreateCommunityDialogProps) {
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
  const [iconUrl, setIconUrl] = useState('');
  const [errors, setErrors] = useState<FieldErrors>({});
  const [alert, setAlert] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const nameRef = useRef<HTMLInputElement | null>(null);
  const descriptionRef = useRef<HTMLTextAreaElement | null>(null);
  const iconRef = useRef<HTMLInputElement | null>(null);
  const alertRef = useRef<HTMLDivElement | null>(null);
  const focusAlertNext = useRef(false);

  useLayoutEffect(() => {
    if (!open) return;
    setName('');
    setDescription('');
    setIconUrl('');
    setErrors({});
    setAlert(null);
    setSubmitting(false);
  }, [open]);

  useEffect(() => {
    if (focusAlertNext.current && alert) {
      focusAlertNext.current = false;
      focusOnNextFrame(alertRef.current);
    }
  }, [alert]);

  const trimmedName = name.trim();
  const canSubmit = trimmedName.length > 0 && !submitting;

  function handleNameChange(next: string): void {
    setName(next);
    if (alert) setAlert(null);
    if (errors.name) setErrors((prev) => ({ ...prev, name: validateCommunityName(next) }));
  }

  function handleDescriptionChange(next: string): void {
    setDescription(next);
    if (alert) setAlert(null);
    if (errors.description) setErrors((prev) => ({ ...prev, description: validateDescription(next) }));
  }

  function handleIconChange(next: string): void {
    setIconUrl(next);
    if (alert) setAlert(null);
    if (errors.iconUrl) setErrors((prev) => ({ ...prev, iconUrl: validateIconUrl(next) }));
  }

  async function handleSubmit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (submitting) return;
    const nextErrors: FieldErrors = {
      name: validateCommunityName(name),
      description: validateDescription(description),
      iconUrl: validateIconUrl(iconUrl),
    };
    setErrors(nextErrors);
    if (nextErrors.name || nextErrors.description || nextErrors.iconUrl) {
      focusOnNextFrame(
        nextErrors.name ? nameRef.current : nextErrors.description ? descriptionRef.current : iconRef.current,
      );
      return;
    }

    const input: CreateCommunityInput = { name: trimmedName };
    const trimmedDescription = description.trim();
    const trimmedIcon = iconUrl.trim();
    if (trimmedDescription.length > 0) input.description = trimmedDescription;
    if (trimmedIcon.length > 0) input.icon_url = trimmedIcon;

    setSubmitting(true);
    setAlert(null);
    try {
      const created = await onCreate(input);
      onCreated(created);
    } catch (error) {
      if (isSessionExpiredError(error)) return;
      focusAlertNext.current = true;
      setAlert(describeActionError(error, "Couldn't create the community. Try again."));
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <Dialog
      open={open}
      onClose={onClose}
      title="Create a community"
      overline="New community"
      description="Give your private space a name. You can change these later in Community settings."
      size="md"
      busy={submitting}
      initialFocusRef={nameRef}
    >
      <form className="form dialog-form" onSubmit={handleSubmit} noValidate aria-busy={submitting || undefined}>
        {alert ? (
          <Alert tone="danger" icon="triangle-alert" alertRef={alertRef} tabIndex={-1}>
            <p>{alert}</p>
          </Alert>
        ) : null}
        <TextField
          label="Community name"
          name="community_name"
          index="01"
          value={name}
          onChange={handleNameChange}
          onBlur={(value) => setErrors((prev) => ({ ...prev, name: validateCommunityName(value) }))}
          error={errors.name}
          helperText={`1–${COMMUNITY_NAME_MAX} characters.`}
          required
          readOnly={submitting}
          autoComplete="off"
          inputRef={nameRef}
        />
        <TextareaField
          label="Description"
          name="community_description"
          index="02"
          value={description}
          onChange={handleDescriptionChange}
          onBlur={(value) => setErrors((prev) => ({ ...prev, description: validateDescription(value) }))}
          error={errors.description}
          helperText="Optional. Tell people what this community is for."
          placeholder="A quiet corner for…"
          maxLength={DESCRIPTION_MAX}
          showCounter
          rows={3}
          readOnly={submitting}
          textareaRef={descriptionRef}
        />
        <TextField
          label="Icon URL"
          name="community_icon_url"
          index="03"
          type="url"
          value={iconUrl}
          onChange={handleIconChange}
          onBlur={(value) => setErrors((prev) => ({ ...prev, iconUrl: validateIconUrl(value) }))}
          error={errors.iconUrl}
          helperText={`Optional. A direct image link (http or https, up to ${ICON_URL_MAX} characters).`}
          placeholder="https://…"
          inputMode="url"
          autoComplete="url"
          autoCapitalize="none"
          autoCorrect="off"
          spellCheck={false}
          readOnly={submitting}
          inputRef={iconRef}
        />
        <div className="dialog-actions">
          <Button type="button" variant="ghost" size="md" disabled={submitting} onClick={onClose}>
            Cancel
          </Button>
          <Button
            type="submit"
            variant="primary"
            size="md"
            loading={submitting}
            loadingLabel="Creating community…"
            disabled={!canSubmit}
          >
            Create community
          </Button>
        </div>
      </form>
    </Dialog>
  );
}
