// VoiceChannelView — Cordial Press ON AIR voice channel pane (replaces the
// Phase 2 voice placeholder inside ChannelContent): ON AIR strip with the
// combined LiveKit/server roster, explicit Join voice consent CTA, Switch here
// when connected elsewhere, and connected controls (Mute / Deafen / Leave).

import type { Channel, Community } from '../../lib/communities-api';
import { Alert } from '../../components/Alert';
import { Avatar } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { CordialMeasure } from '../../components/CordialMotifs';
import { EmptyState } from '../../components/EmptyState';
import { Icon } from '../../components/Icon';
import { rateLimitMessage } from '../auth/error-copy';
import { useCalls } from '../calls/CallsProvider';
import { useVoiceContext } from './VoiceProvider';
import { VoiceControls } from './VoiceControls';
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
  const anySpeaking = roster.some((member) => member.isSpeaking);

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
          <span className="voice-onair">
            <span
              className={reconnectingHere ? 'voice-onair__tally voice-onair__tally--outlined' : 'voice-onair__tally'}
              aria-hidden="true"
            />
            <span className="voice-onair__label type-overline">ON AIR</span>
          </span>
          <div className="voice-stage__heading">
            <h2 id="voice-stage-title" className="voice-stage__title">
              ~{channel.name}
            </h2>
            <p className="voice-stage__meta type-mono-sm">
              {roster.length === 0
                ? 'No one in voice'
                : `${roster.length} ${roster.length === 1 ? 'person' : 'people'} in voice`}
            </p>
          </div>
          <CordialMeasure
            level={anySpeaking ? 3 : 0}
            className={anySpeaking ? 'voice-measure voice-measure--active voice-stage__meter' : 'voice-measure voice-stage__meter'}
          />
        </header>

        {roster.length === 0 ? (
          <div className="voice-stage__empty">
            <EmptyState
              folio="Empty room"
              title="No one's here yet"
              body="Join voice to start talking. Your microphone stays off until you join."
              headingLevel={3}
            />
          </div>
        ) : (
          <ul className="voice-participants" aria-label={`People in ~${channel.name}`}>
            {roster.map((member) => (
              <VoiceParticipantTile key={member.identity} member={member} />
            ))}
          </ul>
        )}
      </section>

      <section className="voice-panel" aria-label={`Voice actions for ~${channel.name}`}>
        {errorHere ? (
          <Alert
            tone={errorHere.tone}
            icon={errorHere.icon}
            role="alert"
            className="voice-error"
          >
            <div className="voice-error__body">
              <p className="voice-error__title">{errorHere.title}</p>
              <p className="voice-error__message">{errorMessage}</p>
              <p className="voice-error__hint">
                {errorHere.channelGone || !isThisTarget
                  ? "You're not connected to voice."
                  : `You're not connected to ~${channel.name}.`}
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
            <p className="voice-connect__overline type-overline">
              <Icon name="loader-circle" size={16} className="spinner" />
              Joining voice…
            </p>
            <p className="voice-connect__hint">
              Requesting microphone access and connecting to ~{channel.name}.
            </p>
            <VoiceControls variant="pane" />
          </div>
        ) : null}

        {connectedHere ? (
          <div className="voice-connect voice-connect--connected">
            <div className="voice-connect__head">
              <div>
                <p className="voice-connect__overline type-overline">
                  {reconnectingHere ? 'Reconnecting voice…' : 'Voice connected'}
                </p>
                <p className="voice-connect__title">You&apos;re in ~{channel.name}</p>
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
              Browse other channels or Friends — voice stays connected from the ON AIR bar.
            </p>
            <VoiceControls variant="pane" />
          </div>
        ) : null}

        {connectedElsewhere || joiningElsewhere ? (
          <div className="voice-connect voice-connect--switch">
            <p className="voice-connect__overline type-overline">
              {joiningElsewhere
                ? `Joining ~${target?.channelName ?? ''}…`
                : reconnectingElsewhere
                  ? `Reconnecting to ~${target?.channelName ?? ''}…`
                  : 'In another voice channel'}
            </p>
            <p className="voice-connect__hint">
              {joiningElsewhere
                ? `You're joining ~${target?.channelName ?? ''}.`
                : `You're connected to ~${target?.channelName ?? ''}.`}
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
                Switching disconnects you from ~{target?.channelName ?? 'your current channel'} and turns on your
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
                Join voice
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
          <p className="voice-tile__username type-mono-sm" title={`@${member.username}`}>
            @{member.username}
          </p>
        ) : null}
        <div className="voice-tile__status">
          <CordialMeasure
            level={member.isSpeaking ? 3 : 0}
            className={
              member.isSpeaking ? 'voice-measure voice-measure--active' : 'voice-measure voice-measure--idle'
            }
          />
          {member.isSpeaking ? <span className="voice-tile__state">Speaking</span> : null}
          {member.isMuted ? (
            <span className="voice-tile__flag">
              <Icon name="mic-off" size={16} />
              Muted
            </span>
          ) : null}
          {member.isDeafened ? (
            <span className="voice-tile__flag">
              <Icon name="headphone-off" size={16} />
              Deafened
            </span>
          ) : null}
        </div>
      </div>
    </li>
  );
}
