// ChannelRow — ruled channel index row: mono index (aria-hidden), `#` or `~`
// glyph, name. Active row gets the flat selected tint plus a 2 px Cordial edge
// marker and aria-current. Accessible name includes the channel kind.

import type { KeyboardEvent as ReactKeyboardEvent, Ref } from 'react';
import type { Channel } from '../lib/communities-api';
import { UnreadDropMarker } from './UnreadDropMarker';

export interface ChannelRowProps {
  channel: Channel;
  /** 1-based display index across the community's channels. */
  index: number;
  active: boolean;
  /** Unread marker: Drop shape + accessible ", unread" in the row name. */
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
  index,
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
  const pad = String(index).padStart(2, '0');
  const glyph = channel.kind === 'text' ? '#' : '~';
  const classes = [
    'channel-row',
    active ? 'channel-row--active' : '',
    unread ? 'channel-row--unread' : '',
  ]
    .filter(Boolean)
    .join(' ');
  const showVoiceCount = channel.kind === 'voice' && voiceCount > 0;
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
      <span className="channel-row__index" aria-hidden="true">
        {pad}
      </span>
      <span className="channel-row__glyph" aria-hidden="true">
        {glyph}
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
      {unread ? <UnreadDropMarker className="channel-row__unread" /> : null}
      {meta ? (
        <span className="channel-row__meta" aria-hidden="true">
          {meta}
        </span>
      ) : null}
    </button>
  );
}
