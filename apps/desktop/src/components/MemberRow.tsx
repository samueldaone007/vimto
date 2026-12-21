// MemberRow — flat ledger row for the Community settings → Members tab:
// monogram avatar, display name + optional "(You)" marker, @username, role stamp
// badge and, when the viewer may act on this member, an accessible Menu with
// the role actions allowed by the server permission matrix.

import type { CommunityMember, Role } from '../lib/communities-api';
import { Avatar } from './Avatar';
import { Icon } from './Icon';
import { Menu, type MenuItemDef } from './Menu';
import { RoleBadge } from './RoleBadge';

export type MemberAction = 'promote' | 'demote' | 'transfer' | 'kick';

type ActionHandler = (action: MemberAction, member: CommunityMember) => void;

export type MemberPresence = 'online' | 'offline' | 'unknown';

export interface MemberRowProps {
  member: CommunityMember;
  viewerRole: Role;
  isSelf: boolean;
  /** Presence from the realtime connection; omitted = not shown. */
  presence?: MemberPresence;
  onAction: ActionHandler;
}

function actionsFor(
  member: CommunityMember,
  viewerRole: Role,
  isSelf: boolean,
  onAction: ActionHandler,
): MenuItemDef[] {
  if (isSelf || viewerRole === 'member') return [];
  if (member.role === 'owner') return [];
  const username = member.user.username;
  const items: MenuItemDef[] = [];

  if (viewerRole === 'owner' || viewerRole === 'admin') {
    if (member.role === 'member') {
      items.push({
        id: 'promote',
        label: 'Make admin',
        icon: 'shield',
        onSelect: () => onAction('promote', member),
      });
    } else if (member.role === 'admin') {
      // Owners and admins may demote another admin (never themselves).
      items.push({
        id: 'demote',
        label: 'Make member',
        icon: 'user',
        onSelect: () => onAction('demote', member),
      });
    }
  }

  if (viewerRole === 'owner') {
    items.push({
      id: 'transfer',
      label: 'Transfer ownership',
      icon: 'crown',
      description: `Make @${username} the community owner`,
      onSelect: () => onAction('transfer', member),
    });
  }

  if (viewerRole === 'owner' || (viewerRole === 'admin' && member.role === 'member')) {
    items.push({
      id: 'kick',
      label: 'Kick member',
      icon: 'door-open',
      tone: 'danger',
      separatorBefore: true,
      description: `Remove @${username} from the community`,
      onSelect: () => onAction('kick', member),
    });
  }

  return items;
}

export function MemberRow({ member, viewerRole, isSelf, presence, onAction }: MemberRowProps) {
  const items = actionsFor(member, viewerRole, isSelf, onAction);
  const username = member.user.username;
  const actionLabel =
    member.role === 'owner'
      ? `@${username} is the community owner`
      : isSelf
        ? 'Your role'
        : `Role: ${member.role}`;
  const presenceLabel =
    presence === 'online'
      ? 'Online'
      : presence === 'offline'
        ? 'Offline'
        : presence === 'unknown'
          ? 'Presence unavailable while offline'
          : '';
  const presenceVisible = presence === 'online' ? 'Online' : presence === 'offline' ? 'Offline' : 'Unknown';

  return (
    <li className="member-row">
      <Avatar name={member.user.display_name} url={member.user.avatar_url} size="sm" stamp={false} />
      <div className="member-row__identity">
        <span className="member-row__name">
          {member.user.display_name}
          {isSelf ? <span className="member-row__you"> (You)</span> : null}
        </span>
        <span className="member-row__username">@{username}</span>
      </div>
      {presence ? (
        <span
          className={`member-presence member-presence--${presence}`}
          title={presenceLabel}
          aria-label={presenceLabel}
        >
          <span className="member-presence__dot" aria-hidden="true" />
          <span className="member-presence__label" aria-hidden="true">
            {presenceVisible}
          </span>
        </span>
      ) : null}
      <RoleBadge role={member.role} />
      {items.length > 0 ? (
        <Menu
          label={`Actions for @${username}`}
          align="end"
          items={items}
          trigger={(triggerProps) => {
            const { ref, ...buttonProps } = triggerProps;
            return (
              <button
                ref={ref}
                {...buttonProps}
                type="button"
                className="icon-btn icon-btn--stamp icon-btn--sm member-row__menu"
                aria-label={`More actions for @${username}`}
                title={`More actions for @${username}`}
              >
                <Icon name="more-horizontal" size={16} />
              </button>
            );
          }}
        />
      ) : (
        <span className="member-row__locked" aria-hidden="true" title={actionLabel}>
          {member.role === 'owner' ? <Icon name="lock" size={16} /> : null}
        </span>
      )}
    </li>
  );
}
