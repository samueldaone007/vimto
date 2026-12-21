// Desktop channel sidebar — ruled channel index (240 px).
// Community masthead (overline, Fraunces headline, description, settings gear
// for owner/admin, leave menu for non-owners), grouped Text/Voice channel rows
// with roving tabindex, an Add channel ghost action for owner/admin, the
// memory-only note when applicable, the user panel and the health colophon.

import { useRef, useState, type KeyboardEvent as ReactKeyboardEvent } from 'react';
import type { PublicUser } from '../../lib/auth-api';
import type { Community } from '../../lib/communities-api';
import { Avatar } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { ChannelRow } from '../../components/ChannelRow';
import { ErrorState } from '../../components/ErrorState';
import { Icon } from '../../components/Icon';
import { IconButton } from '../../components/IconButton';
import { Menu } from '../../components/Menu';
import { ChannelListSkeleton } from '../../components/Skeleton';
import { ConnectionStatus } from '../../components/ConnectionStatus';
import { describeLoadFailure } from '../auth/error-copy';
import { HealthIndicator } from '../shell/HealthIndicator';
import { CreateChannelDialog } from './ChannelDialogs';
import type { WorkspaceController } from './useWorkspace';
import { useVoiceContext } from '../voice/VoiceProvider';
import { DesktopVoiceBar } from '../voice/VoiceBar';

export interface ChannelSidebarProps {
  workspace: WorkspaceController;
  community: Community;
  communityIndex: number;
  user: PublicUser;
  sessionPersisted: boolean;
  onOpenSettings: () => void;
  onOpenProfile: () => void;
  onSignOut: () => void;
  onRequestLeave: (community: Community) => void;
  /** When provided, selecting/creating a channel also returns to the community view. */
  onActivateChannel?: (channelId: string) => void;
  /** Navigate back to the active voice channel (from the ON AIR strip). */
  onNavigateToVoice?: (channelId: string, communityId: string) => void;
}

export function ChannelSidebar({
  workspace,
  community,
  communityIndex,
  user,
  sessionPersisted,
  onOpenSettings,
  onOpenProfile,
  onSignOut,
  onRequestLeave,
  onActivateChannel,
  onNavigateToVoice,
}: ChannelSidebarProps) {
  const [createOpen, setCreateOpen] = useState(false);
  const rowRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const voice = useVoiceContext();
  const channels = workspace.channels;
  const pad = String(communityIndex).padStart(2, '0');
  const canManage = community.role === 'owner' || community.role === 'admin';
  const activeIndex = channels.findIndex((channel) => channel.id === workspace.selectedChannelId);

  const textChannels = channels.filter((channel) => channel.kind === 'text');
  const voiceChannels = channels.filter((channel) => channel.kind === 'voice');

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

  function renderGroup(label: string, items: typeof channels, sectionId: string) {
    if (items.length === 0) return null;
    return (
      <section className="ws-group" aria-labelledby={sectionId}>
        <h3 id={sectionId} className="ws-group__title type-overline">
          <span>{label}</span>
          <span className="ws-group__count" aria-hidden="true">
            {String(items.length).padStart(2, '0')}
          </span>
        </h3>
        <div className="measure-rule" aria-hidden="true">
          <span className="measure-rule__segment" />
          <span className="measure-rule__line" />
        </div>
        <ul className="ws-channel-list">
          {items.map((channel) => {
            const index = channels.findIndex((item) => item.id === channel.id);
            return (
              <li key={channel.id}>
                <ChannelRow
                  channel={channel}
                  index={index + 1}
                  active={channel.id === workspace.selectedChannelId}
                  unread={channel.kind === 'text' && workspace.isChannelUnread(channel.id)}
                  tabIndex={rowTabIndex(index)}
                  onSelect={() =>
                    onActivateChannel ? onActivateChannel(channel.id) : workspace.selectChannel(channel.id)
                  }
                  onKeyDown={(event) => handleChannelKeyDown(event, index)}
                  buttonRef={(node) => {
                    rowRefs.current[index] = node;
                  }}
                  voiceCount={channel.kind === 'voice' ? voice.participantCountFor(channel.id) : 0}
                  voiceSpeaking={channel.kind === 'voice' && voice.hasSpeakingFor(channel.id)}
                />
              </li>
            );
          })}
        </ul>
      </section>
    );
  }

  async function handleCreate(input: Parameters<WorkspaceController['createChannelInSelected']>[0]) {
    const created = await workspace.createChannelInSelected(input);
    const glyph = created.kind === 'text' ? '#' : '~';
    setCreateOpen(false);
    workspace.pushToast('success', `Created ${glyph}${created.name}.`);
    onActivateChannel?.(created.id);
    return created;
  }

  return (
    <div className="ws-sidebar">
      <header className="ws-sidebar__head">
        <div className="ws-sidebar__heading">
          <p className="ws-sidebar__overline type-overline">Community {pad}</p>
          <h2 className="ws-sidebar__name" title={community.name}>
            {community.name}
          </h2>
          {community.description ? (
            <p className="ws-sidebar__desc" title={community.description}>
              {community.description}
            </p>
          ) : null}
        </div>
        <div className="ws-sidebar__actions">
          {canManage ? (
            <IconButton
              label="Community settings"
              icon="settings"
              variant="stamp"
              size="sm"
              onClick={onOpenSettings}
            />
          ) : null}
          {community.role !== 'owner' ? (
            <Menu
              label="Community options"
              align="end"
              items={[
                {
                  id: 'leave',
                  label: 'Leave community',
                  icon: 'door-open',
                  tone: 'danger',
                  onSelect: () => onRequestLeave(community),
                },
              ]}
              trigger={(triggerProps) => {
                const { ref, ...buttonProps } = triggerProps;
                return (
                  <button
                    ref={ref}
                    {...buttonProps}
                    type="button"
                    className="icon-btn icon-btn--ghost icon-btn--sm"
                    aria-label={`Options for ${community.name}`}
                    title="Community options"
                  >
                    <Icon name="more-horizontal" size={18} />
                  </button>
                );
              }}
            />
          ) : null}
        </div>
      </header>

      <nav className="ws-channels" aria-label={`Channels in ${community.name}`}>
        {workspace.channelsStatus === 'loading' ? <ChannelListSkeleton /> : null}

        {workspace.channelsStatus === 'error' ? (
          <ErrorState
            {...describeLoadFailure(workspace.channelsError, 'channels')}
            onRetry={workspace.retryChannels}
            headingLevel={3}
            className="error-slip--compact"
          />
        ) : null}

        {workspace.channelsStatus === 'ready' && channels.length === 0 ? (
          <div className="ws-channels__empty">
            <p className="ws-channels__empty-title">No channels yet</p>
            <p className="ws-channels__empty-body">An owner or admin hasn&apos;t created channels yet. Check back soon.</p>
          </div>
        ) : null}

        {workspace.channelsStatus === 'ready' && channels.length > 0 ? (
          <>
            {renderGroup('Text channels', textChannels, 'ws-text-channels')}
            {renderGroup('Voice channels', voiceChannels, 'ws-voice-channels')}
          </>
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

      {!sessionPersisted ? (
        <p className="session-note ws-sidebar__memory">
          <Icon name="info" size={16} />
          <span>This session is kept in memory only and ends when you reload the app.</span>
        </p>
      ) : null}

      <DesktopVoiceBar onNavigate={onNavigateToVoice ?? (() => undefined)} />

      <div className="ws-userpanel">
        <Avatar name={user.display_name} url={user.avatar_url} size="sm" stamp={false} />
        <div className="ws-userpanel__identity">
          <span className="ws-userpanel__name" title={user.display_name}>
            {user.display_name}
          </span>
          <span className="ws-userpanel__username" title={`@${user.username}`}>
            @{user.username}
          </span>
        </div>
        <div className="ws-userpanel__actions">
          <IconButton label="Edit profile" icon="pencil" variant="ghost" size="sm" onClick={onOpenProfile} />
          <IconButton
            label="Sign out"
            icon="log-out"
            variant="ghost"
            size="sm"
            className="ws-userpanel__signout"
            onClick={onSignOut}
          />
        </div>
      </div>

      <footer className="ws-colophon">
        <HealthIndicator />
        <ConnectionStatus />
      </footer>

      <CreateChannelDialog
        open={createOpen}
        onClose={() => setCreateOpen(false)}
        onCreate={handleCreate}
        onCreated={() => undefined}
      />
    </div>
  );
}
