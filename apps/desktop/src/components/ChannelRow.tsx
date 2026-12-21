// ChannelRow — single sidebar channel row. Plain text label with a small
// carmine dot marker when active; voice rows use a mic glyph, mono participant
// count, and a success tint while someone is speaking. Unread shows a carmine
// dot on the right. Accessible name includes kind, count and unread state.

import type { KeyboardEvent as ReactKeyboardEvent, Ref } from 'react';
import type { Channel } from '../lib/communities-api';
import { Icon } from './Icon';

export interface ChannelRowProps {
  channel: Channel;
  active: boolean;
  /** Unread marker: carmine dot + accessible ", unread" in the row name. */
  unread?: boolean;
  onSelect: () => void;
  tabIndex?: number;
  onKeyDown?: (event: ReactKeyboardEvent<HTMLButtonElement>) => void;
  buttonRef?: Ref<HTMLButtonElement>;
  /** Optional trailing meta text (e.g. "Text" / "Voice" in the settings table). */
  meta?: string;
  /** Voice channel: server/live participant count (omitted when zero). */
  voiceCount?: number;
  /** Voice channel: true when someone in the channel is speaking. */
  voiceSpeaking?: boolean;
}

export function ChannelRow({
  channel,
  active,
  unread = false,
  onSelect,
  tabIndex = 0,
  onKeyDown,
  buttonRef,
  meta,
  voiceCount = 0,
  voiceSpeaking = false,
}: ChannelRowProps) {
  const isVoice = channel.kind === 'voice';
  const classes = [
    'channel-row',
    isVoice ? 'channel-row--voice' : 'channel-row--text',
    active ? 'channel-row--active' : '',
    unread ? 'channel-row--unread' : '',
  ]
    .filter(Boolean)
    .join(' ');
  const showVoiceCount = isVoice && voiceCount > 0;
  const voiceLabel = showVoiceCount
    ? `, ${voiceCount} ${voiceCount === 1 ? 'person' : 'people'} connected`
    : '';
  return (
    <button
      ref={buttonRef}
      type="button"
      className={classes}
      aria-label={`${channel.name}, ${channel.kind} channel${voiceLabel}${unread ? ', unread' : ''}`}
      aria-current={active ? 'page' : undefined}
      tabIndex={tabIndex}
      onClick={onSelect}
      onKeyDown={onKeyDown}
    >
      <span className="channel-row__marker" aria-hidden="true">
        {isVoice ? <Icon name="mic" size={16} /> : <span className="channel-row__dot" />}
      </span>
      <span className="channel-row__name">{channel.name}</span>
      {showVoiceCount ? (
        <span
          className={
            voiceSpeaking
              ? 'channel-row__voice-count channel-row__voice-count--speaking'
              : 'channel-row__voice-count'
          }
          aria-hidden="true"
        >
          {voiceCount > 99 ? '99+' : voiceCount}
        </span>
      ) : null}
      {unread ? <span className="channel-row__unread" aria-hidden="true" /> : null}
      {meta ? (
        <span className="channel-row__meta" aria-hidden="true">
          {meta}
        </span>
      ) : null}
    </button>
  );
}
