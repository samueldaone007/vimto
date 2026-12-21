// Channel content pane — header + text channel view (message stream) or voice
// channel pane. Owner/admin see a quiet Channel options menu (Edit / Delete
// channel) that reuses the ChannelDialogs and ConfirmDialog.

import { useRef, useState, type ReactNode } from 'react';
import type { Channel, Community, UpdateChannelPatch } from '../../lib/communities-api';
import { Alert } from '../../components/Alert';
import { ConfirmDialog } from '../../components/ConfirmDialog';
import { EmptyState } from '../../components/EmptyState';
import { ErrorState } from '../../components/ErrorState';
import { Icon } from '../../components/Icon';
import { Menu } from '../../components/Menu';
import { ContentSkeleton } from '../../components/Skeleton';
import { describeActionError, describeLoadFailure, isSessionExpiredError } from '../auth/error-copy';
import { TextChannelView } from '../chat/TextChannelView';
import { VoiceChannelView } from '../voice/VoiceChannelView';
import { EditChannelDialog } from './ChannelDialogs';
import type { WorkspaceController, WorkspaceNotice } from './useWorkspace';

export interface NoticeBandProps {
  notice: WorkspaceNotice;
  onDismiss: () => void;
}

export function NoticeBand({ notice, onDismiss }: NoticeBandProps) {
  return (
    <div className="ws-notice">
      <Alert
        tone={notice.tone === 'warning' ? 'warning' : 'info'}
        icon={notice.tone === 'warning' ? 'triangle-alert' : 'info'}
        role="status"
        className="ws-notice__alert"
      >
        <div className="ws-notice__body">
          <p>{notice.message}</p>
          <button type="button" className="link-button ws-notice__dismiss" onClick={onDismiss}>
            Dismiss
          </button>
        </div>
      </Alert>
    </div>
  );
}

export interface ChannelContentProps {
  workspace: WorkspaceController;
  community: Community;
  channel: Channel;
  compact?: boolean;
  /** Compact/Android: optional voice strip rendered above the composer. */
  voiceBar?: ReactNode;
}

export function ChannelContent({ workspace, community, channel, compact = false, voiceBar }: ChannelContentProps) {
  const [editOpen, setEditOpen] = useState(false);
  const [deleteOpen, setDeleteOpen] = useState(false);
  const [deleteBusy, setDeleteBusy] = useState(false);
  const [deleteError, setDeleteError] = useState<string | null>(null);
  // In-memory drafts per channel for the lifetime of this workspace (cleared on sign-out).
  const draftsRef = useRef<Map<string, string>>(new Map());

  const canManage = community.role === 'owner' || community.role === 'admin';
  const isText = channel.kind === 'text';
  const glyph = isText ? '#' : '~';

  async function handleDelete(): Promise<void> {
    if (deleteBusy) return;
    setDeleteBusy(true);
    setDeleteError(null);
    try {
      await workspace.deleteChannelAndRefresh(channel.id);
      setDeleteOpen(false);
    } catch (error) {
      if (isSessionExpiredError(error)) return;
      setDeleteError(describeActionError(error, "Couldn't delete the channel. Try again."));
    } finally {
      setDeleteBusy(false);
    }
  }

  async function handleUpdate(channelId: string, patch: UpdateChannelPatch): Promise<Channel> {
    const updated = await workspace.updateChannelAndRefresh(channelId, patch);
    setEditOpen(false);
    workspace.pushToast('success', `Updated ${glyph}${updated.name}.`);
    return updated;
  }

  const deleteTitle = isText ? `Delete #${channel.name}?` : `Delete ${channel.name}?`;
  const deleteBody = isText
    ? "All messages in this channel will be permanently deleted. This can't be undone."
    : "Anyone connected will be disconnected. This can't be undone.";

  return (
    <div className={compact ? 'channel-view channel-view--compact' : 'channel-view'}>
      <header className="channel-header">
        <div className="channel-header__text">
          <h1 className="channel-header__title">{channel.name}</h1>
          {channel.topic ? (
            <p className="channel-header__topic">{channel.topic}</p>
          ) : !isText ? (
            <p className="channel-header__topic">Voice channel</p>
          ) : null}
        </div>
        {canManage ? (
          <Menu
            label={`Channel options for ${glyph}${channel.name}`}
            align="end"
            items={[
              { id: 'edit', label: 'Edit channel', icon: 'pencil', onSelect: () => setEditOpen(true) },
              {
                id: 'delete',
                label: 'Delete channel',
                icon: 'trash-2',
                tone: 'danger',
                separatorBefore: true,
                onSelect: () => {
                  setDeleteError(null);
                  setDeleteOpen(true);
                },
              },
            ]}
            trigger={(triggerProps) => {
              const { ref, ...buttonProps } = triggerProps;
              return (
                <button
                  ref={ref}
                  {...buttonProps}
                  type="button"
                  className="icon-btn icon-btn--ghost icon-btn--md channel-header__menu"
                  aria-label={`Channel options for ${glyph}${channel.name}`}
                  title="Channel options"
                >
                  <Icon name="more-horizontal" size={20} />
                </button>
              );
            }}
          />
        ) : null}
      </header>

      {isText ? (
        <TextChannelView
          key={channel.id}
          workspace={workspace}
          community={community}
          channel={channel}
          compact={compact}
          voiceBar={voiceBar}
          initialDraft={draftsRef.current.get(channel.id) ?? ''}
          onDraftChange={(value) => {
            if (value.length === 0) draftsRef.current.delete(channel.id);
            else draftsRef.current.set(channel.id, value);
          }}
        />
      ) : (
        <VoiceChannelView community={community} channel={channel} compact={compact} />
      )}

      <EditChannelDialog
        open={editOpen}
        channel={channel}
        onClose={() => setEditOpen(false)}
        onUpdate={handleUpdate}
        onUpdated={() => undefined}
      />

      <ConfirmDialog
        open={deleteOpen}
        title={deleteTitle}
        body={deleteBody}
        confirmLabel="Delete channel"
        loadingLabel="Deleting channel…"
        icon="trash-2"
        busy={deleteBusy}
        error={deleteError}
        onCancel={() => {
          if (deleteBusy) return;
          setDeleteOpen(false);
          setDeleteError(null);
        }}
        onConfirm={() => void handleDelete()}
      />
    </div>
  );
}

/** Shared content-area state handling for the desktop channel pane. */
export function ChannelContentArea({
  workspace,
  notice,
}: {
  workspace: WorkspaceController;
  notice: WorkspaceNotice | null;
}) {
  const community = workspace.selectedCommunity;
  const channel = workspace.selectedChannel;

  if (!community) return null;

  let body: ReactNode;
  if (workspace.channelsStatus === 'loading' || workspace.channelsStatus === 'idle') {
    body = <ContentSkeleton />;
  } else if (workspace.channelsStatus === 'error') {
    body = <ErrorState {...describeLoadFailure(workspace.channelsError, 'channels')} onRetry={workspace.retryChannels} />;
  } else if (workspace.channels.length === 0) {
    body = (
      <EmptyState
        title="No channels yet"
        body="An owner or admin hasn't created channels yet. Check back soon."
      />
    );
  } else if (!channel) {
    body = (
      <EmptyState
        title="Pick a channel"
        body="Choose a text or voice channel from the channel list."
      />
    );
  } else {
    body = <ChannelContent workspace={workspace} community={community} channel={channel} />;
  }

  return (
    <main id="ws-main" className="ws-content" tabIndex={-1} data-dialog-fallback>
      {notice ? <NoticeBand notice={notice} onDismiss={workspace.dismissNotice} /> : null}
      {body}
    </main>
  );
}
