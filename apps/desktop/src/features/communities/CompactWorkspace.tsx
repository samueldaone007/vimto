// Compact (<1024 px / mobile) single-pane workspace.
// Clean 56 px top bar (menu or back + context title + quiet Live status),
// stack navigation: Communities → Channel list → Channel content, plus Friends.
// The top-bar menu is the community switcher sheet: Friends, Create, Join,
// Profile, Sign out. Safe areas and 44 px touch targets live in the CSS.

import { useState, type ReactNode } from 'react';
import type { PublicUser } from '../../lib/auth-api';
import type { Community } from '../../lib/communities-api';
import { initialsFromName } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { ChannelRow } from '../../components/ChannelRow';
import { ConnectionStatus } from '../../components/ConnectionStatus';
import { EmptyState } from '../../components/EmptyState';
import { ErrorState } from '../../components/ErrorState';
import { Icon } from '../../components/Icon';
import { Menu } from '../../components/Menu';
import { PwaInstallHint } from '../../components/PwaInstallHint';
import { ChannelListSkeleton, CommunityListSkeleton } from '../../components/Skeleton';
import { Wordmark } from '../../components/Wordmark';
import { RoleBadge } from '../../components/RoleBadge';
import { useCallPushNotifications, type PushToast } from '../../lib/push';
import { usePwaInstall } from '../../lib/pwa';
import { describeLoadFailure } from '../auth/error-copy';
import { CreateChannelDialog } from './ChannelDialogs';
import { ChannelContent, NoticeBand } from './ChannelContent';
import type { SettingsTab } from './CommunitySettingsDialog';
import type { WorkspaceController } from './useWorkspace';
import type { FriendsController, FriendsTab } from '../friends/useFriends';
import { FriendsView } from '../friends/FriendsView';
import { DmChat } from '../dms/DmChat';
import { DmConversationList } from '../dms/DmConversationList';
import type { DmsController } from '../dms/useDms';
import { useVoiceContext } from '../voice/VoiceProvider';
import { CompactVoiceBar } from '../voice/VoiceBar';
import { SessionPersistenceNote } from '../auth/SessionPersistenceNote';

export interface CompactWorkspaceProps {
  workspace: WorkspaceController;
  user: PublicUser;
  sessionPersisted: boolean;
  pushToast: PushToast;
  onSignOut: () => void;
  onOpenCreate: () => void;
  onOpenJoin: () => void;
  onOpenProfile: () => void;
  onOpenSettings: (communityId: string | null, tab?: SettingsTab) => void;
  onRequestLeave: (community: Community) => void;
  view: 'community' | 'friends' | 'dms';
  friendsTab: FriendsTab;
  onSelectFriendsTab: (tab: FriendsTab) => void;
  onOpenFriends: () => void;
  onCloseFriends: () => void;
  friends: FriendsController;
  dms: DmsController;
  onMessageFriend: (friend: PublicUser) => Promise<void> | void;
  onOpenMessages: () => void;
  onCloseMessages: () => void;
  onNavigateToVoice?: (channelId: string, communityId: string) => void;
}

export function CompactWorkspace({
  workspace,
  user,
  sessionPersisted,
  pushToast,
  onSignOut,
  onOpenCreate,
  onOpenJoin,
  onOpenProfile,
  onOpenSettings,
  onRequestLeave,
  view,
  friendsTab,
  onSelectFriendsTab,
  onOpenFriends,
  onCloseFriends,
  friends,
  dms,
  onMessageFriend,
  onOpenMessages,
  onCloseMessages,
  onNavigateToVoice,
}: CompactWorkspaceProps) {
  const voice = useVoiceContext();
  const pwa = usePwaInstall();
  const callPush = useCallPushNotifications(pushToast);
  const isFriends = view === 'friends';
  const isDms = view === 'dms';
  const community = isFriends || isDms ? null : workspace.selectedCommunity;
  const channel = isFriends || isDms ? null : workspace.selectedChannel;

  const screen: 'communities' | 'channels' | 'channel' | 'friends' | 'dms' | 'dm-chat' = isFriends
    ? 'friends'
    : isDms
      ? dms.selectedId
        ? 'dm-chat'
        : 'dms'
      : channel && community
        ? 'channel'
        : community
          ? 'channels'
          : 'communities';

  const dmPeer = dms.selectedConversation?.peer ?? null;
  const title =
    screen === 'friends'
      ? 'Friends'
      : screen === 'dms'
        ? 'Messages'
        : screen === 'dm-chat'
          ? dmPeer?.display_name ?? 'Direct message'
          : screen === 'channel' && channel
            ? channel.name
            : screen === 'channels' && community
              ? community.name
              : null;
  const subtitle =
    screen === 'channel'
      ? community?.name ?? null
      : screen === 'dm-chat' && dmPeer
        ? `@${dmPeer.username}`
        : null;
  const backLabel =
    screen === 'friends'
      ? 'Back to communities'
      : screen === 'dms'
        ? 'Back to communities'
        : screen === 'dm-chat'
          ? 'Back to messages'
          : screen === 'channel'
            ? 'Back to channels'
            : screen === 'channels'
              ? 'Back to communities'
              : null;

  function handleBack(): void {
    if (screen === 'dm-chat') dms.selectConversation(null);
    else if (screen === 'dms') onCloseMessages();
    else if (screen === 'friends') onCloseFriends();
    else if (screen === 'channel') workspace.selectChannel(null);
    else if (screen === 'channels') workspace.selectCommunity(null);
  }

  const unread = dms.unreadTotal;
  const messagesMenuLabel = unread > 0 ? `Messages, ${unread} unread` : 'Messages';
  const navigationItems = [
    { id: 'messages', label: messagesMenuLabel, icon: 'message-square' as const, onSelect: onOpenMessages },
    { id: 'friends', label: 'Friends', icon: 'users' as const, onSelect: onOpenFriends },
    { id: 'create', label: 'Create a community', icon: 'plus' as const, onSelect: onOpenCreate },
    { id: 'join', label: 'Join with code', icon: 'log-in' as const, onSelect: onOpenJoin },
    { id: 'profile', label: 'Edit profile', icon: 'pencil' as const, separatorBefore: true, onSelect: onOpenProfile },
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
      separatorBefore: true,
      onSelect: onSignOut,
    },
  ];

  const voiceBar: ReactNode = (
    <CompactVoiceBar onNavigate={onNavigateToVoice ?? (() => undefined)} />
  );
  const mainClass =
    screen === 'channel' || screen === 'dms' || screen === 'dm-chat'
      ? `compact-main compact-main--channel${screen === 'dms' || screen === 'dm-chat' ? ' compact-main--dms' : ''}`
      : 'compact-main';

  return (
    <div className={voice.isVoiceActive ? 'ws ws--compact has-voice-bar' : 'ws ws--compact'}>
      <header className="compact-bar">
        <div className="compact-bar__left">
          {backLabel ? (
            <button
              type="button"
              className="icon-btn icon-btn--ghost icon-btn--md compact-bar__back"
              aria-label={backLabel}
              title={backLabel}
              onClick={handleBack}
            >
              <Icon name="chevron-left" size={22} />
            </button>
          ) : (
            <Menu
              label="Navigation"
              align="start"
              items={navigationItems}
              trigger={(triggerProps) => {
                const { ref, ...buttonProps } = triggerProps;
                return (
                  <button
                    ref={ref}
                    {...buttonProps}
                    type="button"
                    className="icon-btn icon-btn--ghost icon-btn--md compact-bar__menu"
                    aria-label="Open navigation"
                    title="Menu"
                  >
                    <Icon name="menu" size={22} />
                  </button>
                );
              }}
            />
          )}
          <div className="compact-bar__title">
            {screen === 'communities' ? (
              <Wordmark size="md" />
            ) : (
              <>
                <span className="compact-bar__name" title={title ?? undefined}>
                  {title}
                </span>
                {subtitle ? <span className="compact-bar__subtitle">{subtitle}</span> : null}
              </>
            )}
          </div>
        </div>
        <span className="compact-bar__conn">
          <ConnectionStatus />
        </span>
      </header>

      <SessionPersistenceNote persisted={sessionPersisted} className="compact-memory" />
      <PwaInstallHint className="compact-pwa-hint" />

      <main id="ws-main" className={mainClass} tabIndex={-1} data-dialog-fallback>
        {workspace.notice ? <NoticeBand notice={workspace.notice} onDismiss={workspace.dismissNotice} /> : null}

        {screen === 'dms' ? (
          <DmConversationList
            conversations={dms.conversations}
            status={dms.listStatus}
            error={dms.listError}
            selectedId={dms.selectedId}
            currentUserId={user.id}
            compact
            onSelect={dms.selectConversation}
            onRetry={dms.retryList}
            onOpenFriends={onOpenFriends}
          />
        ) : null}

        {screen === 'dm-chat' && dms.selectedId ? (
          <DmChat key={dms.selectedId} dms={dms} currentUser={user} compact />
        ) : null}

        {screen === 'friends' ? (
          <FriendsView
            friends={friends}
            user={user}
            compact
            tab={friendsTab}
            onTabChange={onSelectFriendsTab}
            onMessageFriend={onMessageFriend}
          />
        ) : null}

        {screen === 'communities' ? (
          <CompactCommunities
            workspace={workspace}
            onOpenCreate={onOpenCreate}
            onOpenJoin={onOpenJoin}
            onOpenSettings={onOpenSettings}
            onRequestLeave={onRequestLeave}
            onOpenFriends={onOpenFriends}
            pendingFriends={friends.pendingIncoming}
            dmsUnread={dms.unreadTotal}
            onOpenMessages={onOpenMessages}
          />
        ) : null}

        {screen === 'channels' && community ? (
          <CompactChannelList
            workspace={workspace}
            community={community}
            onOpenSettings={() => onOpenSettings(community.id, 'general')}
            onRequestLeave={() => onRequestLeave(community)}
          />
        ) : null}

        {screen === 'channel' && community && channel ? (
          <ChannelContent
            workspace={workspace}
            community={community}
            channel={channel}
            compact
            voiceBar={voiceBar}
          />
        ) : null}
      </main>

      {screen !== 'channel' ? voiceBar : null}
    </div>
  );
}

// ---------------------------------------------------------------------------
// Communities root
// ---------------------------------------------------------------------------

function CompactCommunities({
  workspace,
  onOpenCreate,
  onOpenJoin,
  onOpenSettings,
  onRequestLeave,
  onOpenFriends,
  pendingFriends,
  dmsUnread,
  onOpenMessages,
}: {
  workspace: WorkspaceController;
  onOpenCreate: () => void;
  onOpenJoin: () => void;
  onOpenSettings: (communityId: string | null, tab?: SettingsTab) => void;
  onRequestLeave: (community: Community) => void;
  onOpenFriends: () => void;
  pendingFriends: number;
  dmsUnread: number;
  onOpenMessages: () => void;
}) {
  const { communities, communitiesStatus, communitiesError, retryCommunities } = workspace;
  const badge = pendingFriends > 99 ? '99+' : String(pendingFriends);
  const friendsLabel =
    pendingFriends > 0
      ? `Friends, ${badge} pending ${pendingFriends === 1 ? 'request' : 'requests'}`
      : 'Friends';
  const messagesLabel = dmsUnread > 0 ? `Direct messages, ${dmsUnread} unread` : 'Direct messages';

  let content: ReactNode;
  if (communitiesStatus === 'loading') {
    content = <CommunityListSkeleton rows={4} />;
  } else if (communitiesStatus === 'error') {
    content = (
      <ErrorState
        {...describeLoadFailure(communitiesError, 'communities')}
        onRetry={retryCommunities}
        headingLevel={2}
      />
    );
  } else if (communities.length === 0) {
    content = (
      <div className="compact-screen__empty-wrap">
        <EmptyState
          title="No communities yet"
          body="Have an invite code? Join a private community to start chatting."
          primaryAction={{ label: 'Join with code', iconLeft: 'log-in', onClick: onOpenJoin }}
          secondaryAction={{ label: 'Create a community', iconLeft: 'plus', onClick: onOpenCreate }}
          headingLevel={2}
        />
      </div>
    );
  } else {
    content = (
      <>
        <header className="compact-screen__head">
          <div className="compact-screen__heading">
            <h2 className="compact-screen__title">Your communities</h2>
            <p className="compact-screen__subtitle">Pick up where you left off.</p>
          </div>
          <div className="compact-screen__actions">
            <Button type="button" variant="secondary" size="md" iconLeft="log-in" onClick={onOpenJoin}>
              Join with code
            </Button>
            <Button type="button" variant="primary" size="md" iconLeft="plus" onClick={onOpenCreate}>
              Create
            </Button>
          </div>
        </header>

        <ul className="compact-community-list">
          {communities.map((community) => {
            const canManage = community.role === 'owner' || community.role === 'admin';
            return (
              <li key={community.id} className="compact-community">
                <button
                  type="button"
                  className="compact-community__main"
                  aria-label={`Open ${community.name}`}
                  onClick={() => workspace.selectCommunity(community.id, { autoSelectFirstText: false })}
                >
                  <span className="compact-community__monogram" aria-hidden="true">
                    {initialsFromName(community.name)}
                  </span>
                  <span className="compact-community__text">
                    <span className="compact-community__name">{community.name}</span>
                    <span className="compact-community__meta">
                      <RoleBadge role={community.role} />
                      {community.description ? (
                        <span className="compact-community__desc">{community.description}</span>
                      ) : null}
                    </span>
                  </span>
                  <Icon name="chevron-right" size={18} className="compact-community__chevron" />
                </button>
                <Menu
                  label={`Options for ${community.name}`}
                  align="end"
                  items={[
                    ...(canManage
                      ? [
                          {
                            id: 'settings',
                            label: 'Community settings',
                            icon: 'settings' as const,
                            onSelect: () => onOpenSettings(community.id, 'general'),
                          },
                        ]
                      : []),
                    ...(community.role !== 'owner'
                      ? [
                          {
                            id: 'leave',
                            label: 'Leave community',
                            icon: 'door-open' as const,
                            tone: 'danger' as const,
                            separatorBefore: canManage,
                            onSelect: () => onRequestLeave(community),
                          },
                        ]
                      : []),
                  ]}
                  trigger={(triggerProps) => {
                    const { ref, ...buttonProps } = triggerProps;
                    return (
                      <button
                        ref={ref}
                        {...buttonProps}
                        type="button"
                        className="icon-btn icon-btn--ghost icon-btn--md compact-community__menu"
                        aria-label={`Options for ${community.name}`}
                        title="Community options"
                      >
                        <Icon name="more-horizontal" size={20} />
                      </button>
                    );
                  }}
                />
              </li>
            );
          })}
        </ul>
      </>
    );
  }

  return (
    <section className="compact-screen compact-screen--communities" aria-label="Communities">
      <h1 className="visually-hidden">Communities</h1>
      <button
        type="button"
        className="compact-friends-entry compact-messages-entry"
        aria-label={messagesLabel}
        onClick={onOpenMessages}
      >
        <span className="compact-friends-entry__icon" aria-hidden="true">
          <Icon name="message-square" size={20} />
        </span>
        <span className="compact-friends-entry__text">
          <span className="compact-friends-entry__title">Messages</span>
          <span className="compact-friends-entry__meta">
            {dmsUnread > 0
              ? `${dmsUnread} unread ${dmsUnread === 1 ? 'message' : 'messages'}`
              : 'Direct messages with friends'}
          </span>
        </span>
        {dmsUnread > 0 ? (
          <span className="badge compact-friends-entry__badge" aria-hidden="true">
            {dmsUnread > 99 ? '99+' : String(dmsUnread)}
          </span>
        ) : null}
        <Icon name="chevron-right" size={18} className="compact-friends-entry__chevron" />
      </button>
      <button
        type="button"
        className="compact-friends-entry"
        aria-label={friendsLabel}
        onClick={onOpenFriends}
      >
        <span className="compact-friends-entry__icon" aria-hidden="true">
          <Icon name="users" size={20} />
        </span>
        <span className="compact-friends-entry__text">
          <span className="compact-friends-entry__title">Friends</span>
          <span className="compact-friends-entry__meta">
            {pendingFriends > 0
              ? `${pendingFriends} pending ${pendingFriends === 1 ? 'request' : 'requests'}`
              : 'People, requests, and blocked users'}
          </span>
        </span>
        {pendingFriends > 0 ? (
          <span className="badge compact-friends-entry__badge" aria-hidden="true">
            {badge}
          </span>
        ) : null}
        <Icon name="chevron-right" size={18} className="compact-friends-entry__chevron" />
      </button>
      {content}
    </section>
  );
}

// ---------------------------------------------------------------------------
// Channel list screen
// ---------------------------------------------------------------------------

function CompactChannelList({
  workspace,
  community,
  onOpenSettings,
  onRequestLeave,
}: {
  workspace: WorkspaceController;
  community: Community;
  onOpenSettings: () => void;
  onRequestLeave: () => void;
}) {
  const [createOpen, setCreateOpen] = useState(false);
  const voice = useVoiceContext();
  const channels = workspace.channels;
  const canManage = community.role === 'owner' || community.role === 'admin';
  const textChannels = channels.filter((channel) => channel.kind === 'text');
  const voiceChannels = channels.filter((channel) => channel.kind === 'voice');

  async function handleCreate(input: Parameters<WorkspaceController['createChannelInSelected']>[0]) {
    const created = await workspace.createChannelInSelected(input);
    setCreateOpen(false);
    workspace.pushToast('success', `Created ${created.kind === 'voice' ? '~' : '#'}${created.name}.`);
    return created;
  }

  return (
    <section className="compact-screen compact-channels" aria-labelledby="compact-community-title">
      <header className="compact-community-head">
        <div className="compact-community-head__title-row">
          <h1 id="compact-community-title" className="compact-community-head__name">
            {community.name}
          </h1>
          <RoleBadge role={community.role} />
        </div>
        {community.description ? <p className="compact-community-head__desc">{community.description}</p> : null}
        <div className="compact-community-head__actions">
          {canManage ? (
            <Button type="button" variant="secondary" size="md" iconLeft="settings" onClick={onOpenSettings}>
              Community settings
            </Button>
          ) : null}
          {community.role !== 'owner' ? (
            <Button type="button" variant="danger-outline" size="md" iconLeft="door-open" onClick={onRequestLeave}>
              Leave community
            </Button>
          ) : null}
        </div>
      </header>

      {workspace.channelsStatus === 'loading' || workspace.channelsStatus === 'idle' ? <ChannelListSkeleton /> : null}

      {workspace.channelsStatus === 'error' ? (
        <ErrorState
          {...describeLoadFailure(workspace.channelsError, 'channels')}
          onRetry={workspace.retryChannels}
          headingLevel={2}
        />
      ) : null}

      {workspace.channelsStatus === 'ready' && channels.length === 0 ? (
        <EmptyState
          title="No channels yet"
          body="An owner or admin hasn't created channels yet. Check back soon."
          headingLevel={2}
        />
      ) : null}

      {workspace.channelsStatus === 'ready' && channels.length > 0 ? (
        <div className="compact-channel-groups">
          {textChannels.length > 0 ? (
            <section className="ws-group" aria-labelledby="compact-text-channels">
              <h2 id="compact-text-channels" className="ws-group__title">
                Text
              </h2>
              <ul className="ws-channel-list ws-channel-list--compact">
                {textChannels.map((channel) => (
                  <li key={channel.id}>
                    <ChannelRow
                      channel={channel}
                      active={false}
                      unread={workspace.isChannelUnread(channel.id)}
                      onSelect={() => workspace.selectChannel(channel.id)}
                    />
                  </li>
                ))}
              </ul>
            </section>
          ) : null}
          {voiceChannels.length > 0 ? (
            <section className="ws-group" aria-labelledby="compact-voice-channels">
              <h2 id="compact-voice-channels" className="ws-group__title">
                Voice
              </h2>
              <ul className="ws-channel-list ws-channel-list--compact">
                {voiceChannels.map((channel) => (
                  <li key={channel.id}>
                    <ChannelRow
                      channel={channel}
                      active={false}
                      onSelect={() => workspace.selectChannel(channel.id)}
                      voiceCount={voice.participantCountFor(channel.id)}
                      voiceSpeaking={voice.hasSpeakingFor(channel.id)}
                    />
                  </li>
                ))}
              </ul>
            </section>
          ) : null}
        </div>
      ) : null}

      {canManage ? (
        <div className="compact-add-channel">
          <Button type="button" variant="primary" size="md" iconLeft="plus" onClick={() => setCreateOpen(true)}>
            Add channel
          </Button>
        </div>
      ) : null}

      <CreateChannelDialog
        open={createOpen}
        onClose={() => setCreateOpen(false)}
        onCreate={handleCreate}
        onCreated={() => undefined}
      />
    </section>
  );
}
