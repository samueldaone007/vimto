// CommunityPlate — numbered community plate in the desktop spine.
// Azeret Mono index (aria-hidden), monogram, stamped when active, hard print
// shadow on hover, 2 px Cordial edge marker. The button's accessible name is
// "Community {index}: {name}" so the decorative index is never read twice.

import type { KeyboardEvent as ReactKeyboardEvent, Ref } from 'react';
import type { Community } from '../lib/communities-api';
import { initialsFromName } from './Avatar';

export interface CommunityPlateProps {
  community: Community;
  /** 1-based position in the rail. */
  index: number;
  active: boolean;
  tabIndex: number;
  onSelect: () => void;
  onKeyDown?: (event: ReactKeyboardEvent<HTMLButtonElement>) => void;
  buttonRef?: Ref<HTMLButtonElement>;
}

export function CommunityPlate({
  community,
  index,
  active,
  tabIndex,
  onSelect,
  onKeyDown,
  buttonRef,
}: CommunityPlateProps) {
  const pad = String(index).padStart(2, '0');
  const classes = ['plate', active ? 'plate--active' : ''].filter(Boolean).join(' ');
  return (
    <button
      ref={buttonRef}
      type="button"
      className={classes}
      aria-label={`Community ${pad}: ${community.name}`}
      aria-current={active ? 'page' : undefined}
      title={`${pad} · ${community.name}`}
      tabIndex={tabIndex}
      onClick={onSelect}
      onKeyDown={onKeyDown}
    >
      <span className="plate__index" aria-hidden="true">
        {pad}
      </span>
      <span className="plate__monogram" aria-hidden="true">
        {initialsFromName(community.name)}
      </span>
    </button>
  );
}
