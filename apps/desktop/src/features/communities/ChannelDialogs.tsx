// Channel create and edit dialogs (owner/admin only).
// Shared rules: channel name 1–32 `[a-z0-9_-]` (normalized lowercase, duplicate
// 409 → inline name error), topic ≤ 256 (clearing sends explicit null on edit),
// position 0–1000 (edit only). PATCH sends only changed fields.

import { useLayoutEffect, useRef, useState, type FormEvent } from 'react';
import { ApiError } from '../../lib/api';
import type { Channel, ChannelKind, CreateChannelInput, UpdateChannelPatch } from '../../lib/communities-api';
import { Alert } from '../../components/Alert';
import { Button } from '../../components/Button';
import { Dialog } from '../../components/Dialog';
import { Icon } from '../../components/Icon';
import { TextField, TextareaField } from '../../components/TextField';
import { describeActionError, isSessionExpiredError } from '../auth/error-copy';
import { focusOnNextFrame } from '../auth/focus';
import {
  CHANNEL_NAME_MAX,
  POSITION_MAX,
  POSITION_MIN,
  TOPIC_MAX,
  validateChannelName,
  validatePosition,
  validateTopic,
} from './validation';

function mapChannelError(error: unknown, fallback: string): { alert?: string; name?: string; topic?: string; position?: string } {
  if (!(error instanceof ApiError)) return { alert: fallback };
  if (error.isConnectivityError) return { alert: describeActionError(error, fallback) };
  if (error.status === 409) return { name: 'A channel with that name already exists.' };
  if (error.status === 400) {
    const message = error.message || fallback;
    if (message.startsWith('Channel name')) return { name: message };
    if (message.startsWith('Topic')) return { topic: message };
    if (message.startsWith('Position')) return { position: message };
    return { alert: message };
  }
  return { alert: describeActionError(error, fallback) };
}

// ---------------------------------------------------------------------------
// Create channel
// ---------------------------------------------------------------------------

export interface CreateChannelDialogProps {
  open: boolean;
  onClose: () => void;
  onCreate: (input: CreateChannelInput) => Promise<Channel>;
  onCreated: (channel: Channel) => void;
}

export function CreateChannelDialog({ open, onClose, onCreate, onCreated }: CreateChannelDialogProps) {
  const [kind, setKind] = useState<ChannelKind>('text');
  const [name, setName] = useState('');
  const [topic, setTopic] = useState('');
  const [errors, setErrors] = useState<{ name?: string | undefined; topic?: string | undefined }>({});
  const [alert, setAlert] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const nameRef = useRef<HTMLInputElement | null>(null);
  const topicRef = useRef<HTMLTextAreaElement | null>(null);
  const alertRef = useRef<HTMLDivElement | null>(null);

  useLayoutEffect(() => {
    if (!open) return;
    setKind('text');
    setName('');
    setTopic('');
    setErrors({});
    setAlert(null);
    setSubmitting(false);
  }, [open]);

  const canSubmit = name.trim().length > 0 && !submitting;

  function handleNameChange(next: string): void {
    const normalized = next.toLowerCase();
    setName(normalized);
    if (alert) setAlert(null);
    if (errors.name) setErrors((prev) => ({ ...prev, name: validateChannelName(normalized) }));
  }

  function handleTopicChange(next: string): void {
    setTopic(next);
    if (alert) setAlert(null);
    if (errors.topic) setErrors((prev) => ({ ...prev, topic: validateTopic(next) }));
  }

  async function handleSubmit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (submitting) return;
    const nextErrors = { name: validateChannelName(name), topic: validateTopic(topic) };
    setErrors(nextErrors);
    if (nextErrors.name || nextErrors.topic) {
      focusOnNextFrame(nextErrors.name ? nameRef.current : topicRef.current);
      return;
    }
    const input: CreateChannelInput = { name: name.trim().toLowerCase(), kind };
    const trimmedTopic = topic.trim();
    if (trimmedTopic.length > 0) input.topic = trimmedTopic;

    setSubmitting(true);
    setAlert(null);
    try {
      const created = await onCreate(input);
      onCreated(created);
    } catch (error) {
      if (isSessionExpiredError(error)) return;
      const mapped = mapChannelError(error, "Couldn't create the channel. Try again.");
      if (mapped.name) {
        setErrors({ name: mapped.name });
        focusOnNextFrame(nameRef.current);
      } else if (mapped.topic) {
        setErrors({ topic: mapped.topic });
        focusOnNextFrame(topicRef.current);
      } else if (mapped.alert) {
        setAlert(mapped.alert);
        focusOnNextFrame(alertRef.current);
      }
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <Dialog
      open={open}
      onClose={onClose}
      title="Add channel"
      overline="Channels"
      description="Create a text or voice channel for this community."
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

        <fieldset className="kind-picker">
          <legend className="field__label kind-picker__legend">
            <span className="field__index" aria-hidden="true">
              01
            </span>
            <span>Channel type</span>
          </legend>
          <div className="kind-picker__options">
            <label className={kind === 'text' ? 'kind-option kind-option--active' : 'kind-option'}>
              <input
                type="radio"
                name="channel_kind"
                value="text"
                className="visually-hidden kind-option__input"
                checked={kind === 'text'}
                disabled={submitting}
                onChange={() => setKind('text')}
              />
              <Icon name="hash" size={18} />
              <span>Text channel</span>
            </label>
            <label className={kind === 'voice' ? 'kind-option kind-option--active' : 'kind-option'}>
              <input
                type="radio"
                name="channel_kind"
                value="voice"
                className="visually-hidden kind-option__input"
                checked={kind === 'voice'}
                disabled={submitting}
                onChange={() => setKind('voice')}
              />
              <Icon name="volume-2" size={18} />
              <span>Voice channel</span>
            </label>
          </div>
        </fieldset>

        <TextField
          label="Channel name"
          name="channel_name"
          index="02"
          value={name}
          onChange={handleNameChange}
          onBlur={(value) => setErrors((prev) => ({ ...prev, name: validateChannelName(value) }))}
          error={errors.name}
          helperText={`Lowercase letters, numbers, underscores, and hyphens; 1–${CHANNEL_NAME_MAX} characters.`}
          placeholder="e.g. general"
          required
          readOnly={submitting}
          autoComplete="off"
          autoCapitalize="none"
          autoCorrect="off"
          spellCheck={false}
          inputRef={nameRef}
        />

        <TextareaField
          label="Topic"
          name="channel_topic"
          index="03"
          value={topic}
          onChange={handleTopicChange}
          onBlur={(value) => setErrors((prev) => ({ ...prev, topic: validateTopic(value) }))}
          error={errors.topic}
          helperText={`Optional. Up to ${TOPIC_MAX} characters.`}
          placeholder="What is this channel for?"
          maxLength={TOPIC_MAX}
          showCounter
          rows={2}
          readOnly={submitting}
          textareaRef={topicRef}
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
            loadingLabel="Creating channel…"
            disabled={!canSubmit}
          >
            Create channel
          </Button>
        </div>
      </form>
    </Dialog>
  );
}

// ---------------------------------------------------------------------------
// Edit channel
// ---------------------------------------------------------------------------

export interface EditChannelDialogProps {
  open: boolean;
  channel: Channel | null;
  onClose: () => void;
  onUpdate: (channelId: string, patch: UpdateChannelPatch) => Promise<Channel>;
  onUpdated: (channel: Channel) => void;
}

interface EditErrors {
  name?: string | undefined;
  topic?: string | undefined;
  position?: string | undefined;
}

export function EditChannelDialog({ open, channel, onClose, onUpdate, onUpdated }: EditChannelDialogProps) {
  const [name, setName] = useState('');
  const [topic, setTopic] = useState('');
  const [position, setPosition] = useState('0');
  const [errors, setErrors] = useState<EditErrors>({});
  const [alert, setAlert] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const nameRef = useRef<HTMLInputElement | null>(null);
  const topicRef = useRef<HTMLTextAreaElement | null>(null);
  const positionRef = useRef<HTMLInputElement | null>(null);
  const alertRef = useRef<HTMLDivElement | null>(null);

  useLayoutEffect(() => {
    if (!open || !channel) return;
    setName(channel.name);
    setTopic(channel.topic ?? '');
    setPosition(String(channel.position));
    setErrors({});
    setAlert(null);
    setSubmitting(false);
  }, [open, channel]);

  const trimmedName = name.trim().toLowerCase();
  const trimmedTopic = topic.trim();
  const dirty =
    channel !== null &&
    (trimmedName !== channel.name ||
      trimmedTopic !== (channel.topic ?? '') ||
      position.trim() !== String(channel.position));

  function handleNameChange(next: string): void {
    const normalized = next.toLowerCase();
    setName(normalized);
    if (alert) setAlert(null);
    if (errors.name) setErrors((prev) => ({ ...prev, name: validateChannelName(normalized) }));
  }

  function handleTopicChange(next: string): void {
    setTopic(next);
    if (alert) setAlert(null);
    if (errors.topic) setErrors((prev) => ({ ...prev, topic: validateTopic(next) }));
  }

  function handlePositionChange(next: string): void {
    setPosition(next);
    if (alert) setAlert(null);
    if (errors.position) setErrors((prev) => ({ ...prev, position: validatePosition(next) }));
  }

  async function handleSubmit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (submitting || !channel) return;
    const nextErrors: EditErrors = {
      name: validateChannelName(name),
      topic: validateTopic(topic),
      position: validatePosition(position),
    };
    setErrors(nextErrors);
    if (nextErrors.name || nextErrors.topic || nextErrors.position) {
      focusOnNextFrame(
        nextErrors.name ? nameRef.current : nextErrors.topic ? topicRef.current : positionRef.current,
      );
      return;
    }

    const patch: UpdateChannelPatch = {};
    if (trimmedName !== channel.name) patch.name = trimmedName;
    if (trimmedTopic !== (channel.topic ?? '')) patch.topic = trimmedTopic.length === 0 ? null : trimmedTopic;
    const nextPosition = Number.parseInt(position.trim(), 10);
    if (nextPosition !== channel.position) patch.position = nextPosition;
    if (Object.keys(patch).length === 0) {
      onClose();
      return;
    }

    setSubmitting(true);
    setAlert(null);
    try {
      const updated = await onUpdate(channel.id, patch);
      onUpdated(updated);
    } catch (error) {
      if (isSessionExpiredError(error)) return;
      const mapped = mapChannelError(error, "Couldn't save the channel. Try again.");
      if (mapped.name) {
        setErrors((prev) => ({ ...prev, name: mapped.name }));
        focusOnNextFrame(nameRef.current);
      } else if (mapped.topic) {
        setErrors((prev) => ({ ...prev, topic: mapped.topic }));
        focusOnNextFrame(topicRef.current);
      } else if (mapped.position) {
        setErrors((prev) => ({ ...prev, position: mapped.position }));
        focusOnNextFrame(positionRef.current);
      } else if (mapped.alert) {
        setAlert(mapped.alert);
        focusOnNextFrame(alertRef.current);
      }
    } finally {
      setSubmitting(false);
    }
  }

  const glyph = channel?.kind === 'voice' ? '~' : '#';

  return (
    <Dialog
      open={open}
      onClose={onClose}
      title="Edit channel"
      overline={channel ? `${glyph}${channel.name}` : 'Channels'}
      description="Update the channel name, topic, or position."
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
          label="Channel name"
          name="edit_channel_name"
          index="01"
          value={name}
          onChange={handleNameChange}
          onBlur={(value) => setErrors((prev) => ({ ...prev, name: validateChannelName(value) }))}
          error={errors.name}
          helperText={`Lowercase letters, numbers, underscores, and hyphens; 1–${CHANNEL_NAME_MAX} characters.`}
          required
          readOnly={submitting}
          autoComplete="off"
          autoCapitalize="none"
          autoCorrect="off"
          spellCheck={false}
          inputRef={nameRef}
        />

        <TextareaField
          label="Topic"
          name="edit_channel_topic"
          index="02"
          value={topic}
          onChange={handleTopicChange}
          onBlur={(value) => setErrors((prev) => ({ ...prev, topic: validateTopic(value) }))}
          error={errors.topic}
          helperText={`Optional. Clear the field to remove the topic. Up to ${TOPIC_MAX} characters.`}
          placeholder="What is this channel for?"
          maxLength={TOPIC_MAX}
          showCounter
          rows={2}
          readOnly={submitting}
          textareaRef={topicRef}
        />

        <TextField
          label="Position"
          name="edit_channel_position"
          index="03"
          value={position}
          onChange={handlePositionChange}
          onBlur={(value) => setErrors((prev) => ({ ...prev, position: validatePosition(value) }))}
          error={errors.position}
          helperText={`${POSITION_MIN}–${POSITION_MAX}. Lower numbers appear first.`}
          inputMode="numeric"
          autoComplete="off"
          readOnly={submitting}
          inputRef={positionRef}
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
            loadingLabel="Saving changes…"
            disabled={!dirty || submitting}
          >
            Save changes
          </Button>
        </div>
      </form>
    </Dialog>
  );
}
