// Communities workspace — the signed-in Phase 2 home.
// Desktop (>= 1024 px): three-pane Cordial Press shell (rail / channel index /
// content). Compact (< 1024 px): single-pane stack with a slim top bar and
// back navigation. All dialogs (create/join community, profile, community
// settings) and toasts are hosted here so both layouts share one flow.

import { useEffect, useRef, useState } from 'react';
import type { ProfilePatch, PublicUser } from '../../lib/auth-api';
import type { Community } from '../../lib/communities-api';
import { ConfirmDialog } from '../../components/ConfirmDialog';
import { EmptyState } from '../../components/EmptyState';
import { ErrorState } from '../../components/ErrorState';
import { Icon } from '../../components/Icon';
import { ContentSkeleton, ChannelListSkeleton, SkeletonLine } from '../../components/Skeleton';
import { ToastRegion } from '../../components/Toast';
import { useMediaQuery } from '../../lib/useMediaQuery';
import { describeActionError, describeLoadFailure, isSessionExpiredError } from '../auth/error-copy';
import { HealthIndicator } from '../shell/HealthIndicator';
import { ConnectionStatus } from '../../components/ConnectionStatus';
import { ProfileDialog } from '../shell/ProfileDialog';
import { ChannelContentArea, NoticeBand } from './ChannelContent';
import { ChannelSidebar } from './ChannelSidebar';
import { CommunityRail } from './CommunityRail';
import { CommunitySettingsDialog, type SettingsTab } from './CommunitySettingsDialog';
import { CompactWorkspace } from './CompactWorkspace';
import { CreateCommunityDialog } from './CreateCommunityDialog';
import { JoinCommunityDialog } from './JoinCommunityDialog';
import { useWorkspace } from './useWorkspace';
import { useFriends } from '../friends/useFriends';
import { FriendsView } from '../friends/FriendsView';
import { VoiceProvider } from '../voice/VoiceProvider';
import { CallsProvider } from '../calls/CallsProvider';

export interface CommunitiesWorkspaceProps {
  user: PublicUser;
  sessionPersisted: boolean;
  onSignOut: () => Promise<void>;
  onUpdateProfile: (patch: ProfilePatch) => Promise<PublicUser>;
}

type WorkspaceDialog = 'create' | 'join' | 'profile' | 'settings' | null;

export function CommunitiesWorkspace({
  user,
  sessionPersisted,
  onSignOut,
  onUpdateProfile,
}: CommunitiesWorkspaceProps) {
  const isDesktop = useMediaQuery('(min-width: 1024px)');
  const workspace = useWorkspace(user.id, { autoSelectFirstCommunity: isDesktop });
  const friends = useFriends(user.id, workspace.pushToast);
  const [view, setView] = useState<'community' | 'friends'>('community');

  const [dialog, setDialog] = useState<WorkspaceDialog>(null);
  const [settingsTab, setSettingsTab] = useState<SettingsTab>('general');
  const settingsCommunityRef = useRef<string | null>(null);

  const [leaveTarget, setLeaveTarget] = useState<Community | null>(null);
  const [leaveBusy, setLeaveBusy] = useState(false);
  const [leaveError, setLeaveError] = useState<string | null>(null);

  const { selectedCommunityId, selectedCommunity } = workspace;

  // If the community managed by an open settings dialog disappears (deleted or
  // the user was removed elsewhere), close the dialog cleanly.
  useEffect(() => {
    if (dialog !== 'settings') return;
    if (!selectedCommunityId || selectedCommunityId !== settingsCommunityRef.current) {
      setDialog(null);
    }
  }, [dialog, selectedCommunityId]);

  // When the layout becomes desktop (or desktop data arrives) make sure a
  // community is selected even if the compact root had none selected.
  useEffect(() => {
    if (!isDesktop) return;
    if (workspace.communitiesStatus !== 'ready') return;
    if (workspace.selectedCommunityId) return;
    const first = workspace.communities[0];
    if (first) workspace.selectCommunity(first.id);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [isDesktop, workspace.communitiesStatus, workspace.selectedCommunityId, workspace.communities]);

  // If the leave target vanished from the list, drop the confirmation.
  useEffect(() => {
    if (!leaveTarget) return;
    if (!workspace.communities.some((community) => community.id === leaveTarget.id)) {
      setLeaveTarget(null);
      setLeaveError(null);
    }
  }, [leaveTarget, workspace.communities]);

  function openSettings(communityId: string | null, tab: SettingsTab = 'general'): void {
    const targetId = communityId ?? selectedCommunityId;
    if (!targetId) return;
    if (selectedCommunityId !== targetId) workspace.selectCommunity(targetId, { autoSelectFirstText: false });
    settingsCommunityRef.current = targetId;
    setSettingsTab(tab);
    setDialog('settings');
  }

  function requestLeave(community: Community): void {
    setLeaveError(null);
    setLeaveTarget(community);
  }

  async function confirmLeave(): Promise<void> {
    if (!leaveTarget || leaveBusy) return;
    setLeaveBusy(true);
    setLeaveError(null);
    try {
      await workspace.leaveCommunity(leaveTarget.id);
      setLeaveTarget(null);
    } catch (error) {
      if (isSessionExpiredError(error)) return;
      setLeaveError(describeActionError(error, "Couldn't leave the community. Try again."));
    } finally {
      setLeaveBusy(false);
    }
  }

  function handleSignOut(): void {
    void onSignOut();
  }

  function openCommunity(communityId: string): void {
    setView('community');
    workspace.selectCommunity(communityId);
  }

  function activateChannel(channelId: string): void {
    setView('community');
    workspace.selectChannel(channelId);
  }

  function goToVoice(channelId: string, communityId: string): void {
    setView('community');
    workspace.openChannelInCommunity(communityId, channelId);
  }

  const dialogs = (
    <>
      <CreateCommunityDialog
        open={dialog === 'create'}
        onClose={() => setDialog(null)}
        onCreate={workspace.createCommunityAndSelect}
        onCreated={(community) => {
          setView('community');
          setDialog(null);
          workspace.pushToast('success', `Created ${community.name}.`);
        }}
      />
      <JoinCommunityDialog
        open={dialog === 'join'}
        onClose={() => setDialog(null)}
        onJoin={workspace.joinCommunityAndSelect}
        onJoined={(community) => {
          setView('community');
          setDialog(null);
          workspace.pushToast('success', `Joined ${community.name}.`);
        }}
        onAlreadyMember={workspace.refreshCommunities}
      />
      <ProfileDialog
        open={dialog === 'profile'}
        user={user}
        sessionPersisted={sessionPersisted}
        onClose={() => setDialog(null)}
        onSave={onUpdateProfile}
      />
      <CommunitySettingsDialog
        open={dialog === 'settings'}
        initialTab={settingsTab}
        currentUser={user}
        workspace={workspace}
        onClose={() => setDialog(null)}
      />
      <ConfirmDialog
        open={leaveTarget !== null}
        title={leaveTarget ? `Leave ${leaveTarget.name}?` : 'Leave community?'}
        body="You'll need a new invite code to rejoin."
        confirmLabel="Leave community"
        loadingLabel="Leaving…"
        icon="door-open"
        busy={leaveBusy}
        error={leaveError}
        onCancel={() => {
          if (leaveBusy) return;
          setLeaveTarget(null);
          setLeaveError(null);
        }}
        onConfirm={() => void confirmLeave()}
      />
      <ToastRegion toasts={workspace.toasts} onDismiss={workspace.dismissToast} />
    </>
  );

  const community = selectedCommunity;
  const communityIndex = community ? workspace.communities.findIndex((item) => item.id === community.id) + 1 : 0;

  return (
    <VoiceProvider user={user} friends={friends.friends} pushToast={workspace.pushToast}>
      <CallsProvider user={user} pushToast={workspace.pushToast}>
        {isDesktop ? (
        <div className="ws ws--desktop">
      <CommunityRail
        communities={workspace.communities}
        communitiesStatus={workspace.communitiesStatus}
        selectedCommunityId={workspace.selectedCommunityId}
        onSelectCommunity={openCommunity}
        onCreateCommunity={() => setDialog('create')}
        onJoinCommunity={() => setDialog('join')}
        user={user}
        onOpenProfile={() => setDialog('profile')}
        onSignOut={handleSignOut}
        friendsActive={view === 'friends'}
        pendingFriendRequests={friends.pendingIncoming}
        onOpenFriends={() => setView('friends')}
      />

      {view === 'friends' ? (
        <>
          {community ? (
            <ChannelSidebar
              workspace={workspace}
              community={community}
              communityIndex={communityIndex}
              user={user}
              sessionPersisted={sessionPersisted}
              onOpenSettings={() => openSettings(community.id, 'general')}
              onOpenProfile={() => setDialog('profile')}
              onSignOut={handleSignOut}
              onRequestLeave={requestLeave}
              onActivateChannel={activateChannel}
              onNavigateToVoice={goToVoice}
            />
          ) : null}
          <main
            id="ws-main"
            className={`ws-content friends-main${community ? '' : ' ws-friends-wide'}`}
            tabIndex={-1}
            data-dialog-fallback
          >
            <FriendsView friends={friends} user={user} />
          </main>
        </>
      ) : community ? (
        <>
          <ChannelSidebar
            workspace={workspace}
            community={community}
            communityIndex={communityIndex}
            user={user}
            sessionPersisted={sessionPersisted}
            onOpenSettings={() => openSettings(community.id, 'general')}
            onOpenProfile={() => setDialog('profile')}
            onSignOut={handleSignOut}
            onRequestLeave={requestLeave}
            onActivateChannel={activateChannel}
          />
          <ChannelContentArea workspace={workspace} notice={workspace.notice} />
        </>
      ) : workspace.communitiesStatus === 'loading' ? (
        <>
          <div className="ws-sidebar ws-sidebar--skeleton" aria-hidden="true">
            <div className="ws-sidebar__skeleton-head">
              <SkeletonLine width="38%" height={10} />
              <SkeletonLine width="78%" height={22} />
              <SkeletonLine width="58%" height={12} />
            </div>
            <ChannelListSkeleton />
          </div>
          <main id="ws-main" className="ws-content" tabIndex={-1} data-dialog-fallback>
            <ContentSkeleton />
          </main>
        </>
      ) : (
        <main id="ws-main" className="ws-main-wide" tabIndex={-1} data-dialog-fallback>
          {!sessionPersisted ? (
            <p className="session-note ws-wide-memory">
              <Icon name="info" size={16} />
              <span>This session is kept in memory only and ends when you reload the app.</span>
            </p>
          ) : null}
          <div className="ws-wide-body">
            {workspace.notice ? <NoticeBand notice={workspace.notice} onDismiss={workspace.dismissNotice} /> : null}
            {workspace.communitiesStatus === 'error' ? (
              <ErrorState
                {...describeLoadFailure(workspace.communitiesError, 'communities')}
                onRetry={workspace.retryCommunities}
              />
            ) : workspace.communities.length === 0 ? (
              <EmptyState
                folio="Plate 01"
                title="No communities yet"
                body="Have an invite code? Join a private community to start chatting."
                primaryAction={{ label: 'Join with code', iconLeft: 'log-in', onClick: () => setDialog('join') }}
                secondaryAction={{ label: 'Create a community', iconLeft: 'plus', onClick: () => setDialog('create') }}
              />
            ) : (
              <ContentSkeleton />
            )}
          </div>
          <footer className="ws-wide-colophon">
            <div className="ws-wide-colophon__meta">
              <HealthIndicator />
              <ConnectionStatus />
            </div>
            <span className="ws-wide-colophon__folio type-overline" aria-hidden="true">
              Vimto · Cordial Press
            </span>
          </footer>
        </main>
      )}
        </div>
      ) : (
        <CompactWorkspace
          workspace={workspace}
          user={user}
          sessionPersisted={sessionPersisted}
          onSignOut={handleSignOut}
          onOpenCreate={() => setDialog('create')}
          onOpenJoin={() => setDialog('join')}
          onOpenProfile={() => setDialog('profile')}
          onOpenSettings={openSettings}
          onRequestLeave={requestLeave}
          view={view}
          onOpenFriends={() => setView('friends')}
          onCloseFriends={() => {
            setView('community');
            workspace.selectCommunity(null);
          }}
          friends={friends}
          onNavigateToVoice={goToVoice}
        />
      )}
      {dialogs}
      </CallsProvider>
    </VoiceProvider>
  );
}
