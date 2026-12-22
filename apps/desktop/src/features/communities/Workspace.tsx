// Communities workspace — signed-in home after auth.
// Desktop (>= 1024 px): one 256 px sidebar (community switcher, channels or
// Friends filters, On Air card, user footer) + centered content canvas.
// Compact (< 1024 px): single-pane stack with a slim top bar and back
// navigation. All dialogs (create/join community, profile, community settings)
// and toasts are hosted here so both layouts share one flow.

import { useEffect, useRef, useState } from 'react';
import type { ProfilePatch, PublicUser } from '../../lib/auth-api';
import type { Community } from '../../lib/communities-api';
import { describeDmStartError, isDmUuid } from '../../lib/dms-api';
import { ConfirmDialog } from '../../components/ConfirmDialog';
import { EmptyState } from '../../components/EmptyState';
import { ErrorState } from '../../components/ErrorState';
import { ContentSkeleton } from '../../components/Skeleton';
import { ToastRegion } from '../../components/Toast';
import { refreshCallPushStatus, syncCallPushSubscription } from '../../lib/push';
import { installSoundUnlock, playSound, setCallActive, stopAllSounds } from '../../lib/sounds';
import { useMediaQuery } from '../../lib/useMediaQuery';
import { useRealtime } from '../realtime/RealtimeProvider';
import { describeActionError, describeLoadFailure, isSessionExpiredError } from '../auth/error-copy';
import { ProfileDialog } from '../shell/ProfileDialog';
import { ChannelContentArea } from './ChannelContent';
import { CommunitySettingsDialog, type SettingsTab } from './CommunitySettingsDialog';
import { CompactWorkspace } from './CompactWorkspace';
import { CreateCommunityDialog } from './CreateCommunityDialog';
import { JoinCommunityDialog } from './JoinCommunityDialog';
import { useWorkspace } from './useWorkspace';
import { readMemoryFriendsTab, writeMemoryFriendsTab, useFriends, type FriendsTab } from '../friends/useFriends';
import { FriendsView } from '../friends/FriendsView';
import { DmWorkspace } from '../dms/DmWorkspace';
import { useDms } from '../dms/useDms';
import { VoiceProvider } from '../voice/VoiceProvider';
import { CallsProvider } from '../calls/CallsProvider';
import { SessionPersistenceNote } from '../auth/SessionPersistenceNote';
import { WorkspaceSidebar } from './WorkspaceSidebar';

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
  const { subscribe: subscribeRealtime } = useRealtime();
  const workspace = useWorkspace(user.id, { autoSelectFirstCommunity: isDesktop });
  const friends = useFriends(user.id, workspace.pushToast);
  const [view, setView] = useState<'community' | 'friends' | 'dms'>('community');
  const dms = useDms({ userId: user.id, active: view === 'dms', pushToast: workspace.pushToast });
  const [friendsTab, setFriendsTab] = useState<FriendsTab>(() => readMemoryFriendsTab(user.id));
  const dmSeedHandledRef = useRef(false);

  const [dialog, setDialog] = useState<WorkspaceDialog>(null);
  const [settingsTab, setSettingsTab] = useState<SettingsTab>('general');
  const settingsCommunityRef = useRef<string | null>(null);

  const [leaveTarget, setLeaveTarget] = useState<Community | null>(null);
  const [leaveBusy, setLeaveBusy] = useState(false);
  const [leaveError, setLeaveError] = useState<string | null>(null);

  const { selectedCommunityId, selectedCommunity } = workspace;

  // Authenticated web-session start/restore: silently re-attach an existing
  // browser push subscription to this account and refresh notification status.
  useEffect(() => {
    void syncCallPushSubscription();
    void refreshCallPushStatus();
  }, [user.id]);

  // Cordial Tones: unlock Web Audio on the first user gesture after sign-in and
  // silence any running one-shots/tones when the workspace unmounts (logout).
  useEffect(() => {
    const removeUnlock = installSoundUnlock();
    return () => {
      removeUnlock();
      setCallActive(false);
      stopAllSounds();
    };
  }, []);

  // Incoming chat messages: live WS message.created only (never own messages,
  // history, ready snapshots or reconnect replays); @username uses mention tone.
  useEffect(() => {
    const escapedUsername = user.username.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const mentionPattern = new RegExp(`(^|[^a-z0-9_])@${escapedUsername}(?![a-z0-9_])`, 'i');
    return subscribeRealtime((event) => {
      if (event.type !== 'message.created') return;
      const message = event.message;
      if (!message || message.author_id === user.id) return;
      if (typeof message.content !== 'string') return;
      playSound(mentionPattern.test(message.content) ? 'message.mention' : 'message.received');
    });
  }, [subscribeRealtime, user.id, user.username]);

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

  function changeFriendsTab(next: FriendsTab): void {
    setFriendsTab(next);
    writeMemoryFriendsTab(user.id, next);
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

  function openFriends(): void {
    setView('friends');
  }

  function openMessages(): void {
    // On compact, the Messages entry always lands on the conversation list;
    // desktop keeps the last selected chat next to the list.
    if (!isDesktop) dms.selectConversation(null);
    setView('dms');
  }

  function closeMessages(): void {
    setView('community');
    workspace.selectCommunity(null);
  }

  async function messageFriend(friend: PublicUser): Promise<void> {
    try {
      await dms.startConversation(friend.id);
      setView('dms');
    } catch (error) {
      if (isSessionExpiredError(error)) return;
      workspace.pushToast('error', describeDmStartError(error).message);
    }
  }

  // URL seed: /?dm=<conversation_id> opens that conversation once the
  // authenticated workspace + DM list are ready, then clears the query so
  // reloads do not re-open it. A valid /?call=...&from=... push seed wins
  // (CallsProvider clears the query and shows the call overlay first).
  useEffect(() => {
    if (dmSeedHandledRef.current) return;
    if (dms.listStatus !== 'ready') return;
    dmSeedHandledRef.current = true;
    if (typeof window === 'undefined') return;
    let params: URLSearchParams;
    try {
      params = new URLSearchParams(window.location.search);
    } catch {
      return;
    }
    const rawDm = params.get('dm');
    if (!rawDm || !isDmUuid(rawDm)) return;
    const rawCall = params.get('call');
    const rawFrom = params.get('from');
    if (rawCall && rawFrom && isDmUuid(rawCall) && isDmUuid(rawFrom)) return;
    try {
      window.history.replaceState({}, '', window.location.pathname);
    } catch {
      /* ignore history restrictions */
    }
    const target = dms.conversations.find((conversation) => conversation.id === rawDm);
    if (target) {
      dms.selectConversation(target.id);
      setView('dms');
    } else {
      workspace.pushToast('info', 'Conversation not found.');
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [dms.listStatus, dms.conversations]);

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
        pushToast={workspace.pushToast}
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

  return (
    <VoiceProvider user={user} friends={friends.friends} pushToast={workspace.pushToast}>
      <CallsProvider user={user} pushToast={workspace.pushToast}>
        {isDesktop ? (
          <div className="ws ws--desktop">
            <WorkspaceSidebar
              workspace={workspace}
              community={community}
              user={user}
              sessionPersisted={sessionPersisted}
              pushToast={workspace.pushToast}
              communities={workspace.communities}
              communitiesStatus={workspace.communitiesStatus}
              selectedCommunityId={workspace.selectedCommunityId}
              onSelectCommunity={openCommunity}
              onCreateCommunity={() => setDialog('create')}
              onJoinCommunity={() => setDialog('join')}
              view={view}
              unreadTotal={dms.unreadTotal}
              friends={friends}
              friendsTab={friendsTab}
              onSelectMessages={openMessages}
              onSelectFriends={openFriends}
              onSelectFriendsTab={(tab) => {
                setView('friends');
                changeFriendsTab(tab);
              }}
              onOpenProfile={() => setDialog('profile')}
              onSignOut={handleSignOut}
              onOpenSettings={(communityId) => openSettings(communityId ?? null, 'general')}
              onRequestLeave={requestLeave}
              onActivateChannel={activateChannel}
              onNavigateToVoice={goToVoice}
            />

            {view === 'dms' ? (
              <main id="ws-main" className="ws-content ws-content--dms" tabIndex={-1} data-dialog-fallback>
                <DmWorkspace dms={dms} user={user} onOpenFriends={openFriends} />
              </main>
            ) : view === 'friends' ? (
              <main id="ws-main" className="ws-content ws-content--friends" tabIndex={-1} data-dialog-fallback>
                <FriendsView
                  friends={friends}
                  user={user}
                  tab={friendsTab}
                  onTabChange={(tab) => {
                    changeFriendsTab(tab);
                  }}
                  onMessageFriend={messageFriend}
                />
              </main>
            ) : community ? (
              <ChannelContentArea workspace={workspace} notice={workspace.notice} />
            ) : (
              <main id="ws-main" className="ws-main-wide" tabIndex={-1} data-dialog-fallback>
                <div className="ws-wide-body">
                  <SessionPersistenceNote persisted={sessionPersisted} className="ws-wide-note" />
                  {workspace.notice ? (
                    <div className="ws-notice">
                      <div className="ws-notice__body">
                        <p>{workspace.notice.message}</p>
                        <button
                          type="button"
                          className="link-button ws-notice__dismiss"
                          onClick={() => workspace.dismissNotice()}
                        >
                          Dismiss
                        </button>
                      </div>
                    </div>
                  ) : null}
                  {workspace.communitiesStatus === 'error' ? (
                    <ErrorState
                      {...describeLoadFailure(workspace.communitiesError, 'communities')}
                      onRetry={workspace.retryCommunities}
                    />
                  ) : workspace.communitiesStatus === 'ready' && workspace.communities.length === 0 ? (
                    <EmptyState
                      title="No communities yet"
                      body="Have an invite code? Join a private community to start chatting."
                      primaryAction={{ label: 'Join with code', iconLeft: 'log-in', onClick: () => setDialog('join') }}
                      secondaryAction={{
                        label: 'Create a community',
                        iconLeft: 'plus',
                        onClick: () => setDialog('create'),
                      }}
                    />
                  ) : (
                    <ContentSkeleton />
                  )}
                </div>
              </main>
            )}
          </div>
        ) : (
          <CompactWorkspace
            workspace={workspace}
            user={user}
            sessionPersisted={sessionPersisted}
            pushToast={workspace.pushToast}
            onSignOut={handleSignOut}
            onOpenCreate={() => setDialog('create')}
            onOpenJoin={() => setDialog('join')}
            onOpenProfile={() => setDialog('profile')}
            onOpenSettings={openSettings}
            onRequestLeave={requestLeave}
            view={view}
            friendsTab={friendsTab}
            onSelectFriendsTab={(tab) => {
              changeFriendsTab(tab);
            }}
            onOpenFriends={openFriends}
            onCloseFriends={() => {
              setView('community');
              workspace.selectCommunity(null);
            }}
            friends={friends}
            dms={dms}
            onMessageFriend={messageFriend}
            onOpenMessages={openMessages}
            onCloseMessages={closeMessages}
            onNavigateToVoice={goToVoice}
          />
        )}
        {dialogs}
      </CallsProvider>
    </VoiceProvider>
  );
}
