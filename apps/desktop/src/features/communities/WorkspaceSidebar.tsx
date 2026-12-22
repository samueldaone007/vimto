// Desktop single sidebar (256 px) — community switcher header, either the
// plain channel list or the Friends filters, the On Air voice card, and the
// quiet user footer with wordmark + realtime status.

import { useRef, useState, type KeyboardEvent as ReactKeyboardEvent, type ReactNode } from 'react';
import type { PublicUser } from '../../lib/auth-api';
import type { Community } from '../../lib/communities-api';
import { Avatar, initialsFromName } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { ChannelRow } from '../../components/ChannelRow';
import { ConnectionStatus } from '../../components/ConnectionStatus';
import { ErrorState } from '../../components/ErrorState';
import { Icon } from '../../components/Icon';
import { IconButton } from '../../components/IconButton';
import { Menu, type MenuItemDef } from '../../components/Menu';
import { PwaInstallHint } from '../../components/PwaInstallHint';
import { ChannelListSkeleton } from '../../components/Skeleton';
import { Wordmark } from '../../components/Wordmark';
import { useCallPushNotifications, type PushToast } from '../../lib/push';
import { usePwaInstall } from '../../lib/pwa';
import { describeLoadFailure } from '../auth/error-copy';
import { SessionPersistenceNote } from '../auth/SessionPersistenceNote';
import { useRealtime } from '../realtime/RealtimeProvider';
import type { FriendsController, FriendsTab } from '../friends/useFriends';
import { useVoiceContext } from '../voice/VoiceProvider';
import { DesktopVoiceBar } from '../voice/VoiceBar';
import { CreateChannelDialog } from './ChannelDialogs';
import type { LoadStatus, WorkspaceController } from './useWorkspace';

export interface WorkspaceSidebarProps {
  workspace: WorkspaceController;
  community: Community | null;
  user: PublicUser;
  sessionPersisted: boolean;
  pushToast: PushToast;
  communities: Community[];
  communitiesStatus: LoadStatus;
  selectedCommunityId: string | null;
  onSelectCommunity: (communityId: string) => void;
  onCreateCommunity: () => void;
  onJoinCommunity: () => void;
  view: 'community' | 'friends' | 'dms';
  unreadTotal: number;
  friends: FriendsController;
  friendsTab: FriendsTab;
  onSelectMessages: () => void;
  onSelectFriends: () => void;
  onSelectFriendsTab: (tab: FriendsTab) => void;
  onOpenProfile: () => void;
  onSignOut: () => void;
  onOpenSettings: (communityId?: string | null) => void;
  onRequestLeave: (community: Community) => void;
  onActivateChannel: (channelId: string) => void;
  onNavigateToVoice: (channelId: string, communityId: string) => void;
}

const FRIEND_FILTERS: Array<{ id: FriendsTab; label: string }> = [
  { id: 'friends', label: 'People' },
  { id: 'online', label: 'Online' },
  { id: 'requests', label: 'Requests' },
  { id: 'blocked', label: 'Blocked' },
];

function capCount(value: number): string {
  return value > 99 ? '99+' : String(value);
}

export function WorkspaceSidebar({
  workspace,
  community,
  user,
  sessionPersisted,
  pushToast,
  communities,
  communitiesStatus,
  selectedCommunityId,
  onSelectCommunity,
  onCreateCommunity,
  onJoinCommunity,
  view,
  unreadTotal,
  friends,
  friendsTab,
  onSelectMessages,
  onSelectFriends,
  onSelectFriendsTab,
  onOpenProfile,
  onSignOut,
  onOpenSettings,
  onRequestLeave,
  onActivateChannel,
  onNavigateToVoice,
}: WorkspaceSidebarProps) {
  const [createOpen, setCreateOpen] = useState(false);
  const rowRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const voice = useVoiceContext();
  const pwa = usePwaInstall();
  const callPush = useCallPushNotifications(pushToast);
  const { status: realtimeStatus, browserOnline, onlineUserIds } = useRealtime();

  const channels = workspace.channels;
  const canManage = community ? community.role === 'owner' || community.role === 'admin' : false;
  const activeChannelId = view === 'community' ? workspace.selectedChannelId : null;
  const activeIndex = channels.findIndex((channel) => channel.id === activeChannelId);

  const isFriendsView = view === 'friends';
  const isDmsView = view === 'dms';
  const messagesLabel =
    unreadTotal > 0 ? `Direct messages, ${unreadTotal} unread` : 'Direct messages';
  const onlineCount =
    browserOnline && realtimeStatus === 'connected'
      ? friends.friends.filter((friend) => onlineUserIds.has(friend.id)).length
      : 0;

  function focusChannel(index: number): void {
    const count = channels.length;
    if (count === 0) return;
    const next = ((index % count) + count) % count;
    rowRefs.current[next]?.focus({ preventScroll: true });
  }

  function handleChannelKeyDown(event: ReactKeyboardEvent<HTMLButtonElement>, index: number): void {
    switch (event.key) {
      case 'ArrowDown':
        event.preventDefault();
        focusChannel(index + 1);
        break;
      case 'ArrowUp':
        event.preventDefault();
        focusChannel(index - 1);
        break;
      case 'Home':
        event.preventDefault();
        focusChannel(0);
        break;
      case 'End':
        event.preventDefault();
        focusChannel(channels.length - 1);
        break;
      default:
        break;
    }
  }

  function rowTabIndex(index: number): number {
    if (activeIndex >= 0) return index === activeIndex ? 0 : -1;
    return index === 0 ? 0 : -1;
  }

  const switcherItems: MenuItemDef[] = [
    ...communities.map((item) => ({
      id: `community-${item.id}`,
      label: item.name,
      icon: view === 'community' && item.id === selectedCommunityId ? ('check' as const) : undefined,
      onSelect: () => onSelectCommunity(item.id),
    })),
    {
      id: 'create',
      label: 'Create community',
      icon: 'plus' as const,
      separatorBefore: communities.length > 0,
      onSelect: onCreateCommunity,
    },
    { id: 'join', label: 'Join with code', icon: 'log-in' as const, onSelect: onJoinCommunity },
    ...(community
      ? [
          {
            id: 'settings',
            label: 'Community settings',
            icon: 'settings' as const,
            onSelect: () => onOpenSettings(community.id),
          },
        ]
      : []),
    ...(community && community.role !== 'owner'
      ? [
          {
            id: 'leave',
            label: 'Leave community',
            icon: 'door-open' as const,
            tone: 'danger' as const,
            onSelect: () => onRequestLeave(community),
          },
        ]
      : []),
    {
      id: 'friends',
      label: 'Friends',
      icon: 'users' as const,
      separatorBefore: true,
      onSelect: onSelectFriends,
    },
    {
      id: 'profile',
      label: 'Profile',
      icon: 'pencil' as const,
      separatorBefore: true,
      onSelect: onOpenProfile,
    },
    ...(pwa.canInstall
      ? [
          {
            id: 'install',
            label: 'Install app',
            icon: 'download' as const,
            onSelect: () => {
              void pwa.promptInstall();
            },
          },
        ]
      : []),
    ...(callPush.status === 'default' || callPush.status === 'unsubscribed' || callPush.status === 'subscribed'
      ? [
          {
            id: 'call-notifications',
            label: callPush.status === 'subscribed' ? 'Disable call notifications' : 'Enable call notifications',
            icon: (callPush.status === 'subscribed' ? 'bell-off' : 'bell') as 'bell' | 'bell-off',
            disabled: callPush.busy || callPush.cooldownRemaining > 0,
            onSelect: () => {
              void (callPush.status === 'subscribed' ? callPush.disable() : callPush.enable());
            },
          },
        ]
      : []),
    {
      id: 'signout',
      label: 'Sign out',
      icon: 'log-out' as const,
      tone: 'danger' as const,
      onSelect: onSignOut,
    },
  ];

  async function handleCreate(input: Parameters<WorkspaceController['createChannelInSelected']>[0]) {
    const created = await workspace.createChannelInSelected(input);
    setCreateOpen(false);
    workspace.pushToast('success', `Created ${created.kind === 'voice' ? '~' : '#'}${created.name}.`);
    onActivateChannel(created.id);
    return created;
  }

  const switcherName = community?.name ?? (communitiesStatus === 'loading' ? 'Communities' : 'No community');
  const switcherInitials = community ? initialsFromName(community.name) : 'V';

  return (
    <aside className="ws-sidebar" aria-label="Workspace navigation">
      <div className="ws-sidebar__top">
        <div className="ws-sidebar__switcher-row">
          <Menu
            label="Switch community"
            align="start"
            items={switcherItems}
            trigger={(triggerProps) => {
              const { ref, ...buttonProps } = triggerProps;
              return (
                <button
                  ref={ref}
                  {...buttonProps}
                  type="button"
                  className="ws-switcher"
                  aria-label={`Switch community — ${switcherName}`}
                  title="Switch community"
                >
                  <span className="ws-switcher__tile" aria-hidden="true">
                    {community?.icon_url ? (
                      <img src={community.icon_url} alt="" referrerPolicy="no-referrer" />
                    ) : (
                      switcherInitials
                    )}
                  </span>
                  <span className="ws-switcher__name">{switcherName}</span>
                  <Icon name="chevron-down" size={16} className="ws-switcher__chevron" />
                </button>
              );
            }}
          />
          {community && canManage ? (
            <IconButton
              label="Community settings"
              icon="settings"
              variant="ghost"
              size="sm"
              className="ws-sidebar__gear"
              onClick={() => onOpenSettings(community.id)}
            />
          ) : null}
        </div>

        <nav className="ws-primary-nav" aria-label="Workspace sections">
          <button
            type="button"
            className={isDmsView ? 'ws-primary-nav__row ws-primary-nav__row--active' : 'ws-primary-nav__row'}
            aria-label={messagesLabel}
            aria-current={isDmsView ? 'page' : undefined}
            onClick={onSelectMessages}
          >
            <span className="ws-primary-nav__icon" aria-hidden="true">
              <Icon name="message-square" size={18} />
            </span>
            <span className="ws-primary-nav__label">Messages</span>
            {unreadTotal > 0 ? (
              <span className="ws-primary-nav__badge type-mono" aria-hidden="true">
                {capCount(unreadTotal)}
              </span>
            ) : null}
          </button>
        </nav>

        {isFriendsView ? (
          <nav className="ws-nav" aria-label="People filters">
            {FRIEND_FILTERS.map((filter) => {
              const active = friendsTab === filter.id;
              let trailing: ReactNode = null;
              if (filter.id === 'friends') {
                trailing = <span className="ws-nav__count type-mono">{friends.friends.length}</span>;
              } else if (filter.id === 'online') {
                trailing = <span className="ws-nav__count type-mono">{onlineCount}</span>;
              } else if (filter.id === 'requests') {
                trailing =
                  friends.pendingIncoming > 0 ? (
                    <span className="ws-nav__badge type-mono" aria-hidden="true">
                      {capCount(friends.pendingIncoming)}
                    </span>
                  ) : (
                    <span className="ws-nav__count type-mono">0</span>
                  );
              } else if (filter.id === 'blocked') {
                trailing = <span className="ws-nav__count type-mono">{friends.blocks.length}</span>;
              }
              return (
                <button
                  key={filter.id}
                  type="button"
                  className={active ? 'ws-nav__row ws-nav__row--active' : 'ws-nav__row'}
                  aria-current={active ? 'page' : undefined}
                  onClick={() => onSelectFriendsTab(filter.id)}
                >
                  <span className="ws-nav__label">
                    <span className="ws-nav__dot" aria-hidden="true" />
                    <span>{filter.label}</span>
                  </span>
                  {trailing}
                </button>
              );
            })}
          </nav>
        ) : (
          <nav className="ws-channels" aria-label={community ? `Channels in ${community.name}` : 'Channels'}>
            {workspace.channelsStatus === 'loading' ? <ChannelListSkeleton /> : null}

            {workspace.channelsStatus === 'error' ? (
              <ErrorState
                {...describeLoadFailure(workspace.channelsError, 'channels')}
                onRetry={workspace.retryChannels}
                headingLevel={3}
                className="error-state--compact"
              />
            ) : null}

            {workspace.channelsStatus === 'ready' && channels.length === 0 ? (
              <div className="ws-channels__empty">
                <p className="ws-channels__empty-title">No channels yet</p>
                <p className="ws-channels__empty-body">
                  An owner or admin hasn&apos;t created channels yet. Check back soon.
                </p>
              </div>
            ) : null}

            {workspace.channelsStatus === 'ready' && channels.length > 0 ? (
              <ul className="ws-channel-list">
                {channels.map((channel, index) => (
                  <li key={channel.id}>
                    <ChannelRow
                      channel={channel}
                      active={channel.id === activeChannelId}
                      unread={channel.kind === 'text' && workspace.isChannelUnread(channel.id)}
                      tabIndex={rowTabIndex(index)}
                      onSelect={() => onActivateChannel(channel.id)}
                      onKeyDown={(event) => handleChannelKeyDown(event, index)}
                      buttonRef={(node) => {
                        rowRefs.current[index] = node;
                      }}
                      voiceCount={channel.kind === 'voice' ? voice.participantCountFor(channel.id) : 0}
                      voiceSpeaking={channel.kind === 'voice' && voice.hasSpeakingFor(channel.id)}
                    />
                  </li>
                ))}
              </ul>
            ) : null}

            {canManage ? (
              <Button
                type="button"
                variant="ghost"
                size="sm"
                iconLeft="plus"
                className="ws-add-channel"
                onClick={() => setCreateOpen(true)}
              >
                Add channel
              </Button>
            ) : null}
          </nav>
        )}
      </div>

      <div className="ws-sidebar__bottom">
        <DesktopVoiceBar
          channels={channels}
          community={community}
          onNavigate={onNavigateToVoice}
        />
        <SessionPersistenceNote persisted={sessionPersisted} className="ws-sidebar__note" />
        <PwaInstallHint className="ws-sidebar__pwa" />
        <div className="ws-userpanel">
          <button
            type="button"
            className="ws-userpanel__identity"
            aria-label={`Profile — ${user.display_name}`}
            title="Profile"
            onClick={onOpenProfile}
          >
            <Avatar name={user.display_name} url={user.avatar_url} size="sm" />
            <span className="ws-userpanel__text">
              <span className="ws-userpanel__name" title={user.display_name}>
                {user.display_name}
              </span>
              <span className="ws-userpanel__username" title={`@${user.username}`}>
                @{user.username}
              </span>
            </span>
          </button>
          <IconButton
            label="Sign out"
            icon="log-out"
            variant="ghost"
            size="sm"
            className="ws-userpanel__signout"
            onClick={onSignOut}
          />
        </div>
        <div className="ws-colophon">
          <Wordmark size="sm" className="ws-colophon__wordmark" />
          <span className="ws-colophon__status">
            <ConnectionStatus />
          </span>
        </div>
      </div>

      <CreateChannelDialog
        open={createOpen}
        onClose={() => setCreateOpen(false)}
        onCreate={handleCreate}
        onCreated={() => undefined}
      />
    </aside>
  );
}
