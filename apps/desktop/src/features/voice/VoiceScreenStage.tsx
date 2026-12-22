// VoiceScreenStage — shared screen-share stage for the voice room pane and
// the compact voice sheet. Shows a clean local-sharing status with a visible
// Stop sharing action, or the remote sharer's muted, unmirrored, contain-fit
// video with a `{name} is sharing their screen` label. Returns null when no
// one is sharing.

import { Button } from '../../components/Button';
import { Icon } from '../../components/Icon';
import { ScreenShareVideo } from '../../components/ScreenShareVideo';
import type { VoiceController } from './useVoice';

export interface VoiceScreenStageProps {
  voice: VoiceController;
  compact?: boolean;
  channelName?: string;
}

export function VoiceScreenStage({ voice, compact = false, channelName }: VoiceScreenStageProps) {
  if (voice.localSharingScreen) {
    return (
      <section
        className={compact ? 'voice-screen voice-screen--local voice-screen--compact' : 'voice-screen voice-screen--local'}
        aria-label="Screen sharing"
      >
        <div className="voice-screen__local">
          <span className="voice-screen__local-icon" aria-hidden="true">
            <Icon name="screen-share" size={22} />
          </span>
          <div className="voice-screen__local-text">
            <p className="voice-screen__title">You&apos;re sharing your screen</p>
            <p className="voice-screen__hint">
              {voice.status === 'reconnecting'
                ? 'Reconnecting voice… Your screen share will resume automatically.'
                : channelName
                  ? `Everyone in ${channelName} can see it.`
                  : 'Everyone in this room can see it.'}
            </p>
          </div>
          <Button
            type="button"
            variant="secondary"
            size="md"
            iconLeft="screen-share-off"
            className="voice-screen__stop"
            onClick={voice.stopScreenShare}
          >
            Stop sharing
          </Button>
        </div>
      </section>
    );
  }

  if (voice.remoteScreenSharing) {
    const sharerName = voice.remoteScreenSharerName ?? 'Someone';
    return (
      <section
        className={compact ? 'voice-screen voice-screen--compact' : 'voice-screen'}
        aria-label={`${sharerName} is sharing their screen`}
      >
        <header className="voice-screen__bar">
          <span className="voice-screen__sharing">
            <Icon name="screen-share" size={16} />
            <span>{sharerName} is sharing their screen</span>
          </span>
        </header>
        <div className="voice-screen__viewport">
          <ScreenShareVideo
            track={voice.remoteScreenTrack}
            label={`${sharerName}'s shared screen`}
            className="voice-screen__video"
          />
          {!voice.remoteScreenTrack ? (
            <div className="voice-screen__pending" role="status" aria-live="polite">
              <Icon name="loader-circle" size={18} className="spinner" />
              <span>Connecting shared screen…</span>
            </div>
          ) : null}
        </div>
      </section>
    );
  }

  return null;
}
