// Desktop community rail — the Cordial Press spine.
// 72 px sunken column: wordmark plate, numbered community plates with roving
// tabindex (Up/Down move, Enter/Space activates, Home/End jump), then the
// "+" add plate (Create / Join menu) and the You avatar plate (Profile / Sign
// out menu) pinned at the bottom.

import { useRef, type KeyboardEvent as ReactKeyboardEvent } from 'react';
import type { PublicUser } from '../../lib/auth-api';
import type { Community } from '../../lib/communities-api';
import { Avatar } from '../../components/Avatar';
import { CommunityPlate } from '../../components/CommunityPlate';
import { Icon } from '../../components/Icon';
import { Menu, type MenuItemDef } from '../../components/Menu';
import { Wordmark } from '../../components/Wordmark';
import type { LoadStatus } from './useWorkspace';

export interface CommunityRailProps {
  communities: Community[];
  communitiesStatus: LoadStatus;
  selectedCommunityId: string | null;
  onSelectCommunity: (communityId: string) => void;
  onCreateCommunity: () => void;
  onJoinCommunity: () => void;
  user: PublicUser;
  onOpenProfile: () => void;
  onSignOut: () => void;
  friendsActive: boolean;
  pendingFriendRequests: number;
  onOpenFriends: () => void;
}

export function CommunityRail({
  communities,
  communitiesStatus,
  selectedCommunityId,
  onSelectCommunity,
  onCreateCommunity,
  onJoinCommunity,
  user,
  onOpenProfile,
  onSignOut,
  friendsActive,
  pendingFriendRequests,
  onOpenFriends,
}: CommunityRailProps) {
  const plateRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const activeIndex = friendsActive ? -1 : communities.findIndex((community) => community.id === selectedCommunityId);
  const pendingBadge = pendingFriendRequests > 99 ? '99+' : String(pendingFriendRequests);
  const friendsLabel =
    pendingFriendRequests > 0
      ? `Friends, ${pendingBadge} pending ${pendingFriendRequests === 1 ? 'request' : 'requests'}`
      : 'Friends';
  const friendsTitle =
    pendingFriendRequests > 0 ? `Friends — ${pendingBadge} pending request${pendingFriendRequests === 1 ? '' : 's'}` : 'Friends';

  function focusAndSelect(index: number): void {
    const count = communities.length;
    if (count === 0) return;
    const next = ((index % count) + count) % count;
    plateRefs.current[next]?.focus({ preventScroll: true });
  }

  function handlePlateKeyDown(event: ReactKeyboardEvent<HTMLButtonElement>, index: number): void {
    switch (event.key) {
      case 'ArrowDown':
      case 'ArrowRight':
        event.preventDefault();
        focusAndSelect(index + 1);
        break;
      case 'ArrowUp':
      case 'ArrowLeft':
        event.preventDefault();
        focusAndSelect(index - 1);
        break;
      case 'Home':
        event.preventDefault();
        focusAndSelect(0);
        break;
      case 'End':
        event.preventDefault();
        focusAndSelect(communities.length - 1);
        break;
      default:
        break;
    }
  }

  const addItems: MenuItemDef[] = [
    { id: 'create', label: 'Create a community', icon: 'plus', onSelect: onCreateCommunity },
    { id: 'join', label: 'Join with code', icon: 'log-in', onSelect: onJoinCommunity },
  ];

  const accountItems: MenuItemDef[] = [
    { id: 'profile', label: 'Edit profile', icon: 'pencil', onSelect: onOpenProfile },
    {
      id: 'signout',
      label: 'Sign out',
      icon: 'log-out',
      tone: 'danger',
      separatorBefore: true,
      onSelect: onSignOut,
    },
  ];

  const activeTabIndex = (index: number): number => {
    if (activeIndex >= 0) return index === activeIndex ? 0 : -1;
    return index === 0 ? 0 : -1;
  };

  return (
    <nav className="ws-rail" aria-label="Communities">
      <div className="ws-rail__brand" title="Vimto">
        <Wordmark size="sm" />
      </div>

      <div className="ws-rail__rule" aria-hidden="true" />

      <ul className="ws-rail__utilities" aria-label="Friends">
        <li
          className={['ws-rail__plate-item', friendsActive ? 'ws-rail__plate-item--active' : '']
            .filter(Boolean)
            .join(' ')}
        >
          <button
            type="button"
            className={['plate', 'plate--friends', friendsActive ? 'plate--active' : ''].filter(Boolean).join(' ')}
            aria-label={friendsLabel}
            aria-current={friendsActive ? 'page' : undefined}
            title={friendsTitle}
            onClick={onOpenFriends}
          >
            <Icon name="users" size={20} />
            {pendingFriendRequests > 0 ? (
              <span className="plate__badge" aria-hidden="true">
                {pendingBadge}
              </span>
            ) : null}
          </button>
        </li>
      </ul>

      <div className="ws-rail__rule ws-rail__rule--short" aria-hidden="true" />

      {communitiesStatus === 'loading' ? (
        <div className="ws-rail__skeleton" role="status" aria-live="polite">
          <span className="visually-hidden">Loading communities…</span>
          {[0, 1, 2].map((item) => (
            <span key={item} className="skeleton ws-rail__skeleton-plate" aria-hidden="true" />
          ))}
        </div>
      ) : (
        <ul className="ws-rail__plates" aria-label="Your communities">
          {communities.map((community, index) => (
            <li
              key={community.id}
              className={[
                'ws-rail__plate-item',
                !friendsActive && community.id === selectedCommunityId ? 'ws-rail__plate-item--active' : '',
              ]
                .filter(Boolean)
                .join(' ')}
            >
              <CommunityPlate
                community={community}
                index={index + 1}
                active={!friendsActive && community.id === selectedCommunityId}
                tabIndex={activeTabIndex(index)}
                onSelect={() => onSelectCommunity(community.id)}
                onKeyDown={(event) => handlePlateKeyDown(event, index)}
                buttonRef={(node) => {
                  plateRefs.current[index] = node;
                }}
              />
            </li>
          ))}
        </ul>
      )}

      <div className="ws-rail__bottom">
        <Menu
          label="Add a community"
          align="start"
          items={addItems}
          trigger={(triggerProps) => {
            const { ref, ...buttonProps } = triggerProps;
            return (
              <button
                ref={ref}
                {...buttonProps}
                type="button"
                className="plate plate--add"
                aria-label="Add a community"
                title="Add a community — create or join"
              >
                <Icon name="plus" size={20} />
              </button>
            );
          }}
        />

        <Menu
          label="Your account"
          align="start"
          items={accountItems}
          trigger={(triggerProps) => {
            const { ref, ...buttonProps } = triggerProps;
            return (
              <button
                ref={ref}
                {...buttonProps}
                type="button"
                className="plate plate--you"
                aria-label={`Your account — ${user.display_name}`}
                title={`You — @${user.username}`}
              >
                <Avatar name={user.display_name} url={user.avatar_url} size="sm" stamp={false} />
              </button>
            );
          }}
        />
      </div>
    </nav>
  );
}
