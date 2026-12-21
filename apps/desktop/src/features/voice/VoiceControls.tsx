// VoiceControls — Mute / Deafen / Leave controls shared by the desktop sidebar
// ON AIR strip, compact mini-bar, compact sheet and voice channel pane.
//
// - Mute: `aria-pressed` = muted, label/icon swap "Mute microphone"/"Unmute
//   microphone". Disabled while reconnecting/joining and while deafened
//   (undeafen first; title explains why).
// - Deafen: local only, `aria-pressed` = deafened, label "Deafen"/"Undeafen".
// - Leave: danger-outline stamp (desktop/pane/sheet) or danger ghost square
//   (compact mini-bar), accessible name always "Leave voice".

import { Button } from '../../components/Button';
import { IconButton } from '../../components/IconButton';
import { useVoiceContext } from './VoiceProvider';

export interface VoiceControlsProps {
  variant: 'bar-desktop' | 'bar-compact' | 'pane' | 'sheet';
}

export function VoiceControls({ variant }: VoiceControlsProps) {
  const voice = useVoiceContext();
  const connected = voice.status === 'connected';
  const joining = voice.status === 'joining';
  const reconnecting = voice.status === 'reconnecting';

  const muteDisabled = !connected || voice.deafened;
  const muteLabel = voice.muted ? 'Unmute microphone' : 'Mute microphone';
  const muteTitle = voice.deafened
    ? 'Undeafen to change your microphone.'
    : joining
      ? 'Joining voice…'
      : reconnecting
        ? 'Reconnecting voice…'
        : muteLabel;

  const deafenLabel = voice.deafened ? 'Undeafen' : 'Deafen';
  const deafenTitle = joining ? 'Joining voice…' : reconnecting ? 'Reconnecting voice…' : deafenLabel;
  const muteIcon = voice.muted ? 'mic-off' : 'mic';
  const deafenIcon = voice.deafened ? 'headphone-off' : 'headphones';

  const classes = ['voice-ctrls', `voice-ctrls--${variant}`].join(' ');

  if (variant === 'bar-compact') {
    return (
      <div className={classes}>
        <IconButton
          label={muteLabel}
          icon={muteIcon}
          variant="ghost"
          size="md"
          pressed={voice.muted}
          disabled={muteDisabled}
          title={muteTitle}
          className="voice-icon-btn voice-icon-btn--mute"
          onClick={voice.toggleMute}
        />
        <IconButton
          label={deafenLabel}
          icon={deafenIcon}
          variant="ghost"
          size="md"
          pressed={voice.deafened}
          disabled={!connected}
          title={deafenTitle}
          className="voice-icon-btn voice-icon-btn--deafen"
          onClick={voice.toggleDeafen}
        />
        <IconButton
          label="Leave voice"
          icon="phone-off"
          variant="ghost"
          size="md"
          title="Leave voice"
          className="voice-icon-btn voice-icon-btn--danger voice-icon-btn--leave"
          onClick={() => voice.leave()}
        />
      </div>
    );
  }

  if (variant === 'bar-desktop') {
    return (
      <div className={classes}>
        <IconButton
          label={muteLabel}
          icon={muteIcon}
          variant="ghost"
          size="sm"
          pressed={voice.muted}
          disabled={muteDisabled}
          title={muteTitle}
          className="voice-icon-btn voice-icon-btn--mute"
          onClick={voice.toggleMute}
        />
        <IconButton
          label={deafenLabel}
          icon={deafenIcon}
          variant="ghost"
          size="sm"
          pressed={voice.deafened}
          disabled={!connected}
          title={deafenTitle}
          className="voice-icon-btn voice-icon-btn--deafen"
          onClick={voice.toggleDeafen}
        />
        <Button
          type="button"
          variant="danger-outline"
          size="sm"
          iconLeft="phone-off"
          aria-label="Leave voice"
          title="Leave voice"
          className="voice-ctrl voice-ctrl--leave"
          onClick={() => voice.leave()}
        >
          Leave
        </Button>
      </div>
    );
  }

  // pane / sheet: large labelled stamp controls with visible labels.
  return (
    <div className={classes}>
      <Button
        type="button"
        variant="secondary"
        size="md"
        iconLeft={muteIcon}
        aria-label={muteLabel}
        aria-pressed={voice.muted}
        title={muteTitle}
        disabled={muteDisabled}
        className="voice-ctrl voice-ctrl--mute"
        onClick={voice.toggleMute}
      >
        {voice.muted ? 'Unmute' : 'Mute'}
      </Button>
      <Button
        type="button"
        variant="secondary"
        size="md"
        iconLeft={deafenIcon}
        aria-label={deafenLabel}
        aria-pressed={voice.deafened}
        title={deafenTitle}
        disabled={!connected}
        className="voice-ctrl voice-ctrl--deafen"
        onClick={voice.toggleDeafen}
      >
        {deafenLabel}
      </Button>
      <Button
        type="button"
        variant="danger-outline"
        size="md"
        iconLeft="phone-off"
        aria-label="Leave voice"
        title="Leave voice"
        className="voice-ctrl voice-ctrl--leave"
        onClick={() => voice.leave()}
      >
        Leave
      </Button>
    </div>
  );
}
