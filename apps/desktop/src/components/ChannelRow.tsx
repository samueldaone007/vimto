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
  return (
    <button
      ref={buttonRef}
      type="button"
      className={classes}
      aria-label={`${channel.name}, ${channel.kind} channel${unread ? ', unread' : ''}`}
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
      {unread ? <UnreadDropMarker className="channel-row__unread" /> : null}
      {meta ? (
        <span className="channel-row__meta" aria-hidden="true">
          {meta}
        </span>
      ) : null}
    </button>
  );
}
