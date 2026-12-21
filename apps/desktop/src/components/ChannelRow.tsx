// ChannelRow — ruled channel index row: mono index (aria-hidden), `#` or `~`
// glyph, name. Active row gets the flat selected tint plus a 2 px Cordial edge
// marker and aria-current. Accessible name includes the channel kind.

import type { KeyboardEvent as ReactKeyboardEvent, Ref } from 'react';
import type { Channel } from '../lib/communities-api';

export interface ChannelRowProps {
  channel: Channel;
  /** 1-based display index across the community's channels. */
  index: number;
  active: boolean;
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
  onSelect,
  tabIndex = 0,
  onKeyDown,
  buttonRef,
  meta,
}: ChannelRowProps) {
  const pad = String(index).padStart(2, '0');
  const glyph = channel.kind === 'text' ? '#' : '~';
  const classes = ['channel-row', active ? 'channel-row--active' : ''].filter(Boolean).join(' ');
  return (
    <button
      ref={buttonRef}
      type="button"
      className={classes}
      aria-label={`${channel.name}, ${channel.kind} channel`}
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
      {meta ? (
        <span className="channel-row__meta" aria-hidden="true">
          {meta}
        </span>
      ) : null}
    </button>
  );
}
