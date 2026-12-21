// Compact (<1024 px / Android) single-pane workspace.
// Slim persistent top bar (back / wordmark / screen title + avatar account
// menu), stack navigation: Communities list → Channel list → Channel content.
// Safe areas, 44 px touch targets and mobile-first CSS live in workspace.css.

import { useState, type ReactNode } from 'react';
import type { PublicUser } from '../../lib/auth-api';
import type { Community } from '../../lib/communities-api';
import { Avatar, initialsFromName } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { ChannelRow } from '../../components/ChannelRow';
import { EmptyState } from '../../components/EmptyState';
import { ErrorState } from '../../components/ErrorState';
import { Icon } from '../../components/Icon';
import { Menu } from '../../components/Menu';
import { ChannelListSkeleton, CommunityListSkeleton } from '../../components/Skeleton';
import { ConnectionStatus } from '../../components/ConnectionStatus';
import { Wordmark } from '../../components/Wordmark';
import { RoleBadge } from '../../components/RoleBadge';
import { describeLoadFailure } from '../auth/error-copy';
import { HealthIndicator } from '../shell/HealthIndicator';
import { CreateChannelDialog } from './ChannelDialogs';
import { ChannelContent, NoticeBand } from './ChannelContent';
import type { SettingsTab } from './CommunitySettingsDialog';
import type { WorkspaceController } from './useWorkspace';
import type { FriendsController } from '../friends/useFriends';
import { FriendsView } from '../friends/FriendsView';
import { useVoiceContext } from '../voice/VoiceProvider';
import { CompactVoiceBar } from '../voice/VoiceBar';

export interface CompactWorkspaceProps {
  workspace: WorkspaceController;
  user: PublicUser;
  sessionPersisted: boolean;
  onSignOut: () => void;
  onOpenCreate: () => void;
  onOpenJoin: () => void;
  onOpenProfile: () => void;
  onOpenSettings: (communityId: string | null, tab?: SettingsTab) => void;
  onRequestLeave: (community: Community) => void;
  view: 'community' | 'friends';
  onOpenFriends: () => void;
  onCloseFriends: () => void;
  friends: FriendsController;
  onNavigateToVoice?: (channelId: string, communityId: string) => void;
}

export function CompactWorkspace({
  workspace,
  user,
  sessionPersisted,
  onSignOut,
  onOpenCreate,
  onOpenJoin,
  onOpenProfile,
  onOpenSettings,
  onRequestLeave,
  view,
  onOpenFriends,
  onCloseFriends,
  friends,
  onNavigateToVoice,
}: CompactWorkspaceProps) {
  const voice = useVoiceContext();
  const isFriends = view === 'friends';
  const community = isFriends ? null : workspace.selectedCommunity;
  const channel = isFriends ? null : workspace.selectedChannel;

  const screen: 'communities' | 'channels' | 'channel' | 'friends' = isFriends
    ? 'friends'
    : channel && community
      ? 'channel'
      : community
        ? 'channels'
        : 'communities';
  const communityIndex = workspace.communities.findIndex((item) => item.id === community?.id) + 1;
  const channelIndex = channel ? workspace.channels.findIndex((item) => item.id === channel.id) + 1 : 0;
  const pad = String(communityIndex).padStart(2, '0');

  const glyph = channel?.kind === 'voice' ? '~' : '#';

  const title =
    screen === 'friends'
      ? 'Friends'
      : screen === 'channel' && channel
        ? `${glyph} ${channel.name}`
        : screen === 'channels' && community
          ? community.name
          : null;
  const backLabel =
    screen === 'friends'
      ? 'Back to communities'
      : screen === 'channel'
        ? 'Back to channels'
        : screen === 'channels'
          ? 'Back to communities'
          : null;

  function handleBack(): void {
    if (screen === 'friends') onCloseFriends();
    else if (screen === 'channel') workspace.selectChannel(null);
    else if (screen === 'channels') workspace.selectCommunity(null);
  }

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
          ) : null}
          <div className="compact-bar__title">
            {screen === 'communities' ? (
              <Wordmark size="sm" />
            ) : screen === 'friends' ? (
              <>
                <span className="compact-bar__overline type-overline">Social</span>
                <span className="compact-bar__name" title="Friends">
                  Friends
                </span>
              </>
            ) : screen === 'channel' && community ? (
              <>
                <span className="compact-bar__overline type-overline">{community.name}</span>
                <span className="compact-bar__name" title={title ?? undefined}>
                  {title}
                </span>
              </>
            ) : (
              <>
                <span className="compact-bar__overline type-overline">Community {pad}</span>
                <span className="compact-bar__name" title={title ?? undefined}>
                  {title}
                </span>
              </>
            )}
          </div>
        </div>

        <Menu
          label="Your account"
          align="end"
          items={[
            { id: 'profile', label: 'Edit profile', icon: 'pencil', onSelect: onOpenProfile },
            {
              id: 'signout',
              label: 'Sign out',
              icon: 'log-out',
              tone: 'danger',
              separatorBefore: true,
              onSelect: onSignOut,
            },
          ]}
          trigger={(triggerProps) => {
            const { ref, ...buttonProps } = triggerProps;
            return (
              <button
                ref={ref}
                {...buttonProps}
                type="button"
                className="compact-bar__user"
                aria-label={`Account menu for ${user.display_name}`}
                title={`@${user.username}`}
              >
                <Avatar name={user.display_name} url={user.avatar_url} size="sm" stamp={false} />
              </button>
            );
          }}
        />
      </header>

      {!sessionPersisted ? (
        <p className="session-note compact-memory">
          <Icon name="info" size={16} />
          <span>This session is kept in memory only and ends when you reload the app.</span>
        </p>
      ) : null}

      <main
        id="ws-main"
        className={screen === 'channel' ? 'compact-main compact-main--channel' : 'compact-main'}
        tabIndex={-1}
        data-dialog-fallback
      >
        {workspace.notice ? <NoticeBand notice={workspace.notice} onDismiss={workspace.dismissNotice} /> : null}

        {screen === 'friends' ? <FriendsView friends={friends} user={user} compact /> : null}

        {screen === 'communities' ? (
          <CompactCommunities
            workspace={workspace}
            onOpenCreate={onOpenCreate}
            onOpenJoin={onOpenJoin}
            onOpenSettings={onOpenSettings}
            onRequestLeave={onRequestLeave}
            onOpenFriends={onOpenFriends}
            pendingFriends={friends.pendingIncoming}
          />
        ) : null}

        {screen === 'channels' && community ? (
          <CompactChannelList
            workspace={workspace}
            community={community}
            pad={pad}
            onOpenSettings={() => onOpenSettings(null, 'general')}
            onRequestLeave={() => onRequestLeave(community)}
          />
        ) : null}

        {screen === 'channel' && community && channel ? (
          <ChannelContent
            workspace={workspace}
            community={community}
            channel={channel}
            index={channelIndex}
            compact
          />
        ) : null}
      </main>

      <footer className="compact-colophon">
        <HealthIndicator />
        <ConnectionStatus />
      </footer>

      <CompactVoiceBar onNavigate={onNavigateToVoice ?? (() => undefined)} />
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
}: {
  workspace: WorkspaceController;
  onOpenCreate: () => void;
  onOpenJoin: () => void;
  onOpenSettings: (communityId: string | null, tab?: SettingsTab) => void;
  onRequestLeave: (community: Community) => void;
  onOpenFriends: () => void;
  pendingFriends: number;
}) {
  const { communities, communitiesStatus, communitiesError, retryCommunities } = workspace;
  const badge = pendingFriends > 99 ? '99+' : String(pendingFriends);
  const friendsLabel =
    pendingFriends > 0
      ? `Friends, ${badge} pending ${pendingFriends === 1 ? 'request' : 'requests'}`
      : 'Friends';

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
          folio="Plate 01"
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
          <div>
            <p className="compact-screen__overline type-overline">Your communities</p>
            <p className="compact-screen__title">Pick up where you left off</p>
          </div>
          <div className="compact-screen__actions">
            <Button type="button" variant="primary" size="md" iconLeft="log-in" onClick={onOpenJoin}>
              Join with code
            </Button>
            <Button type="button" variant="secondary" size="md" iconLeft="plus" onClick={onOpenCreate}>
              Create
            </Button>
          </div>
        </header>

        <ul className="compact-community-list">
          {communities.map((community, index) => {
            const pad = String(index + 1).padStart(2, '0');
            const canManage = community.role === 'owner' || community.role === 'admin';
            return (
              <li key={community.id} className="compact-community">
                <button
                  type="button"
                  className="compact-community__main"
                  aria-label={`Open ${community.name}`}
                  onClick={() => workspace.selectCommunity(community.id, { autoSelectFirstText: false })}
                >
                  <span className="compact-community__index type-mono-sm" aria-hidden="true">
                    {pad}
                  </span>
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
              : 'Requests, search, and blocked users'}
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
  pad,
  onOpenSettings,
  onRequestLeave,
}: {
  workspace: WorkspaceController;
  community: Community;
  pad: string;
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
    const glyph = created.kind === 'text' ? '#' : '~';
    setCreateOpen(false);
    workspace.pushToast('success', `Created ${glyph}${created.name}.`);
    return created;
  }

  return (
    <section className="compact-screen compact-channels" aria-labelledby="compact-community-title">
      <header className="compact-community-head">
        <p className="compact-community-head__overline type-overline">Community {pad}</p>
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

      <div className="measure-rule" aria-hidden="true">
        <span className="measure-rule__segment" />
        <span className="measure-rule__line" />
      </div>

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
          folio="No channels"
          title="No channels yet"
          body="An owner or admin hasn't created channels yet. Check back soon."
          headingLevel={2}
        />
      ) : null}

      {workspace.channelsStatus === 'ready' && channels.length > 0 ? (
        <div className="compact-channel-groups">
          {textChannels.length > 0 ? (
            <section className="ws-group" aria-labelledby="compact-text-channels">
              <h2 id="compact-text-channels" className="ws-group__title type-overline">
                <span>Text channels</span>
                <span className="ws-group__count" aria-hidden="true">
                  {String(textChannels.length).padStart(2, '0')}
                </span>
              </h2>
              <div className="measure-rule" aria-hidden="true">
                <span className="measure-rule__segment" />
                <span className="measure-rule__line" />
              </div>
              <ul className="ws-channel-list ws-channel-list--compact">
                {textChannels.map((channel) => (
                  <li key={channel.id}>
                    <ChannelRow
                      channel={channel}
                      index={channels.findIndex((item) => item.id === channel.id) + 1}
                      active={false}
                      unread={channel.kind === 'text' && workspace.isChannelUnread(channel.id)}
                      onSelect={() => workspace.selectChannel(channel.id)}
                    />
                  </li>
                ))}
              </ul>
            </section>
          ) : null}
          {voiceChannels.length > 0 ? (
            <section className="ws-group" aria-labelledby="compact-voice-channels">
              <h2 id="compact-voice-channels" className="ws-group__title type-overline">
                <span>Voice channels</span>
                <span className="ws-group__count" aria-hidden="true">
                  {String(voiceChannels.length).padStart(2, '0')}
                </span>
              </h2>
              <div className="measure-rule" aria-hidden="true">
                <span className="measure-rule__segment" />
                <span className="measure-rule__line" />
              </div>
              <ul className="ws-channel-list ws-channel-list--compact">
                {voiceChannels.map((channel) => (
                  <li key={channel.id}>
                    <ChannelRow
                      channel={channel}
                      index={channels.findIndex((item) => item.id === channel.id) + 1}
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
