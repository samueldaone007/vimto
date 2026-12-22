// VoiceChannelView — voice room stage inside the channel pane: quiet header,
// roster with circular avatars and speaking rings, explicit Join voice consent
// CTA, Switch here when connected elsewhere, and connected Mute / Deafen /
// Leave controls.

import type { Channel, Community } from '../../lib/communities-api';
import { Alert } from '../../components/Alert';
import { Avatar } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { EmptyState } from '../../components/EmptyState';
import { Icon } from '../../components/Icon';
import { rateLimitMessage } from '../auth/error-copy';
import { useCalls } from '../calls/CallsProvider';
import { useVoiceContext } from './VoiceProvider';
import { VoiceControls } from './VoiceControls';
import { VoiceScreenStage } from './VoiceScreenStage';
import type { VoiceRosterMember } from './roster';

export interface VoiceChannelViewProps {
  community: Community;
  channel: Channel;
  compact?: boolean;
}

export function VoiceChannelView({ community, channel, compact = false }: VoiceChannelViewProps) {
  const voice = useVoiceContext();
  const calls = useCalls();
  const callBusy = calls.blocksVoice;
  const roster = voice.getRoster(channel.id);
  const target = voice.target;
  const isThisTarget = target?.channelId === channel.id;

  const joiningHere = isThisTarget && voice.status === 'joining';
  const connectedHere = isThisTarget && (voice.status === 'connected' || voice.status === 'reconnecting');
  const reconnectingHere = connectedHere && voice.status === 'reconnecting';
  const errorHere = isThisTarget && voice.status === 'error' ? voice.error : null;

  const connectedElsewhere =
    !isThisTarget &&
    target !== null &&
    (voice.status === 'connected' || voice.status === 'reconnecting');
  const joiningElsewhere = !isThisTarget && target !== null && voice.status === 'joining';
  const reconnectingElsewhere = connectedElsewhere && voice.status === 'reconnecting';
  const showJoin =
    (!isThisTarget && !connectedElsewhere && !joiningElsewhere) || (isThisTarget && voice.status === 'idle');

  const cooldownRemaining = voice.cooldownRemaining;
  const errorMessage =
    errorHere && errorHere.cooldownSecs !== null && cooldownRemaining > 0
      ? rateLimitMessage(cooldownRemaining)
      : errorHere?.message;

  function handleJoin(): void {
    void voice.join({ id: channel.id, name: channel.name }, { id: community.id, name: community.name });
  }

  return (
    <div className={compact ? 'voice-view voice-view--compact' : 'voice-view'}>
      <section className="voice-stage" aria-labelledby="voice-stage-title">
        <header className="voice-stage__head">
          <div className="voice-stage__heading">
            <h2 id="voice-stage-title" className="voice-stage__title">
              {channel.name}
            </h2>
            <p className="voice-stage__meta">
              <span
                className={reconnectingHere ? 'voice-dot voice-dot--muted' : 'voice-dot'}
                aria-hidden="true"
              />
              <span>
                {roster.length === 0
                  ? 'No one in voice'
                  : `${roster.length} ${roster.length === 1 ? 'person' : 'people'} in room`}
              </span>
            </p>
          </div>
        </header>

        {connectedHere && (voice.localSharingScreen || voice.remoteScreenSharing) ? (
          <VoiceScreenStage voice={voice} compact={compact} channelName={channel.name} />
        ) : null}

        {roster.length === 0 ? (
          <div className="voice-stage__empty">
            <EmptyState
              title="No one's here yet"
              body="Join voice to start talking. Your microphone stays off until you join."
              headingLevel={3}
            />
          </div>
        ) : (
          <ul className="voice-participants" aria-label={`People in ${channel.name}`}>
            {roster.map((member) => (
              <VoiceParticipantTile key={member.identity} member={member} />
            ))}
          </ul>
        )}
      </section>

      <section className="voice-panel" aria-label={`Voice actions for ${channel.name}`}>
        {errorHere ? (
          <Alert tone={errorHere.tone} icon={errorHere.icon} role="alert" className="voice-error">
            <div className="voice-error__body">
              <p className="voice-error__title">{errorHere.title}</p>
              <p className="voice-error__message">{errorMessage}</p>
              <p className="voice-error__hint">
                {errorHere.channelGone || !isThisTarget
                  ? "You're not connected to voice."
                  : `You're not connected to ${channel.name}.`}
              </p>
              <div className="voice-error__actions">
                {errorHere.canRetry && !errorHere.channelGone ? (
                  <Button
                    type="button"
                    variant="secondary"
                    size="md"
                    iconLeft="rotate-cw"
                    disabled={cooldownRemaining > 0}
                    onClick={voice.retry}
                  >
                    Try again
                  </Button>
                ) : null}
                <Button type="button" variant="ghost" size="md" onClick={voice.dismissError}>
                  Dismiss
                </Button>
              </div>
            </div>
          </Alert>
        ) : null}

        {joiningHere ? (
          <div className="voice-connect voice-connect--joining">
            <p className="voice-connect__label">
              <Icon name="loader-circle" size={16} className="spinner" />
              Joining voice…
            </p>
            <p className="voice-connect__hint">
              Requesting microphone access and connecting to {channel.name}.
            </p>
            <VoiceControls variant="pane" />
          </div>
        ) : null}

        {connectedHere ? (
          <div className="voice-connect voice-connect--connected">
            <div className="voice-connect__head">
              <div>
                <p className="voice-connect__label">
                  {reconnectingHere ? 'Reconnecting voice…' : 'Voice connected'}
                </p>
                <p className="voice-connect__title">You&apos;re in {channel.name}</p>
              </div>
              <div className="voice-connect__flags">
                {voice.muted ? (
                  <span className="voice-flag">
                    <Icon name="mic-off" size={16} />
                    {voice.deafened ? 'Muted' : 'You are muted'}
                  </span>
                ) : null}
                {voice.deafened ? (
                  <span className="voice-flag">
                    <Icon name="headphone-off" size={16} />
                    Deafened
                  </span>
                ) : null}
              </div>
            </div>
            <p className="voice-connect__hint">
              Browse other channels or Friends — voice stays connected from the On Air card.
            </p>
            <VoiceControls variant="pane" />
          </div>
        ) : null}

        {connectedElsewhere || joiningElsewhere ? (
          <div className="voice-connect voice-connect--switch">
            <p className="voice-connect__label">
              {joiningElsewhere
                ? `Joining ${target?.channelName ?? ''}…`
                : reconnectingElsewhere
                  ? `Reconnecting to ${target?.channelName ?? ''}…`
                  : 'In another voice channel'}
            </p>
            <p className="voice-connect__hint">
              {joiningElsewhere
                ? `You're joining ${target?.channelName ?? ''}.`
                : `You're connected to ${target?.channelName ?? ''}.`}
            </p>
            <div className="voice-join__row">
              <Button
                type="button"
                variant="primary"
                size="lg"
                iconLeft="volume-2"
                disabled={joiningElsewhere || reconnectingElsewhere || cooldownRemaining > 0 || callBusy}
                title={callBusy ? 'Finish your call first.' : undefined}
                onClick={handleJoin}
              >
                Switch here
              </Button>
            </div>
            {callBusy ? (
              <p className="voice-call-hint">Finish your call first.</p>
            ) : cooldownRemaining > 0 ? (
              <p className="voice-cooldown" role="status">
                {rateLimitMessage(cooldownRemaining)}
              </p>
            ) : (
              <p className="voice-consent">
                Switching disconnects you from {target?.channelName ?? 'your current channel'} and turns on your
                microphone here.
              </p>
            )}
          </div>
        ) : null}

        {showJoin ? (
          <div className="voice-join">
            <div className="voice-join__row">
              <Button
                type="button"
                variant="primary"
                size="lg"
                iconLeft="volume-2"
                disabled={cooldownRemaining > 0 || callBusy}
                title={callBusy ? 'Finish your call first.' : undefined}
                onClick={handleJoin}
              >
                Join {channel.name}
              </Button>
            </div>
            <p className="voice-consent">
              Joining turns on your microphone. It&apos;s only used while you&apos;re connected.
            </p>
            {callBusy ? (
              <p className="voice-call-hint">Finish your call first.</p>
            ) : cooldownRemaining > 0 ? (
              <p className="voice-cooldown" role="status">
                {rateLimitMessage(cooldownRemaining)}
              </p>
            ) : null}
          </div>
        ) : null}
      </section>
    </div>
  );
}

export function VoiceParticipantTile({ member }: { member: VoiceRosterMember }) {
  const classes = [
    'voice-tile',
    member.isSpeaking ? 'voice-tile--speaking' : '',
    member.isMuted ? 'voice-tile--muted' : '',
  ]
    .filter(Boolean)
    .join(' ');
  const statusLabel = member.isDeafened
    ? 'Deafened'
    : member.isMuted
      ? 'Muted'
      : member.isSpeaking
        ? 'Speaking'
        : 'Listening';
  const statusClass = [
    'voice-tile__state',
    member.isSpeaking ? 'voice-tile__state--speaking' : '',
    member.isMuted || member.isDeafened ? 'voice-tile__state--muted' : '',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <li className={classes}>
      <div className="voice-tile__avatar">
        <Avatar name={member.displayName} url={member.avatarUrl} size="lg" />
      </div>
      <div className="voice-tile__body">
        <p className="voice-tile__name-row">
          <span className="voice-tile__name" title={member.displayName}>
            {member.displayName}
          </span>
          {member.isLocal ? <span className="badge voice-tile__you">You</span> : null}
        </p>
        {member.username ? (
          <p className="voice-tile__username type-mono" title={`@${member.username}`}>
            @{member.username}
          </p>
        ) : null}
        <p className={statusClass}>
          {member.isMuted || member.isDeafened ? <Icon name="mic-off" size={14} /> : null}
          {statusLabel}
        </p>
        {member.isSharingScreen ? (
          <p className="voice-tile__sharing">
            <Icon name="screen-share" size={14} />
            Sharing screen
          </p>
        ) : null}
      </div>
    </li>
  );
}
