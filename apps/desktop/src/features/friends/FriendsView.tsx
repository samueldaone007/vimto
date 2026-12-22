// FriendsView — centered Modern Cordial people surface (desktop + compact).
// The active filter lives in the sidebar on desktop (People / Online /
// Requests / Blocked) and in a quiet filter strip on compact. Content is
// centered at max-w-4xl: Add-by-username card on People, quiet friend rows
// with Voice / Video / more actions, incoming + outgoing requests, blocked
// users, and every confirm/error path from Phase 5 preserved.

import { useEffect, useState, type ReactNode } from 'react';
import type { PublicUser } from '../../lib/auth-api';
import type { FriendRequest } from '../../lib/friends-api';
import { Alert } from '../../components/Alert';
import { Avatar } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { ConfirmDialog } from '../../components/ConfirmDialog';
import { EmptyState } from '../../components/EmptyState';
import { ErrorState } from '../../components/ErrorState';
import { Icon } from '../../components/Icon';
import { Menu } from '../../components/Menu';
import { PresenceIndicator, type PresenceStatus } from '../../components/PresenceIndicator';
import {
  describeFriendActionError,
  describeFriendRequestActionError,
  describeFriendsLoadFailure,
  isSessionExpiredError,
} from '../auth/error-copy';
import { useRealtime } from '../realtime/RealtimeProvider';
import { useCalls } from '../calls/CallsProvider';
import { AddFriendSearch } from './AddFriendSearch';
import type { FriendsController, FriendsTab } from './useFriends';

const requestDateFormatter = new Intl.DateTimeFormat(undefined, { day: '2-digit', month: 'short', year: 'numeric' });
const requestFullFormatter = new Intl.DateTimeFormat(undefined, {
  weekday: 'long',
  year: 'numeric',
  month: 'long',
  day: 'numeric',
  hour: 'numeric',
  minute: '2-digit',
});

function formatRequestDate(iso: string): string {
  const date = new Date(iso);
  return Number.isNaN(date.getTime()) ? iso : requestDateFormatter.format(date);
}
function formatRequestFull(iso: string): string {
  const date = new Date(iso);
  return Number.isNaN(date.getTime()) ? iso : requestFullFormatter.format(date);
}

function capCount(value: number): string {
  return value > 99 ? '99+' : String(value);
}

const FILTERS: Array<{ id: FriendsTab; label: string }> = [
  { id: 'friends', label: 'People' },
  { id: 'online', label: 'Online' },
  { id: 'requests', label: 'Requests' },
  { id: 'blocked', label: 'Blocked' },
];

export interface FriendsViewProps {
  friends: FriendsController;
  user: PublicUser;
  compact?: boolean;
  tab: FriendsTab;
  onTabChange: (tab: FriendsTab) => void;
  /** POST /v1/dms { user_id } and navigate to that conversation (errors toasted by parent). */
  onMessageFriend: (friend: PublicUser) => Promise<void> | void;
}

type PendingRequestAction = { id: string; action: 'accept' | 'decline' } | null;

export function FriendsView({ friends, user, compact = false, tab, onTabChange, onMessageFriend }: FriendsViewProps) {
  const { status: realtimeStatus, browserOnline, onlineUserIds, voiceStates } = useRealtime();
  const calls = useCalls();

  const callsBlocked = calls.phase !== 'idle' || calls.starting || calls.cooldownRemaining > 0;
  const callButtonTitle = (action: string): string =>
    calls.phase !== 'idle'
      ? 'Finish your call first.'
      : calls.starting
        ? 'Starting call…'
        : calls.cooldownRemaining > 0
          ? `Try again in ${calls.cooldownRemaining}s.`
          : action;

  const [pendingRequest, setPendingRequest] = useState<PendingRequestAction>(null);
  const [requestAlert, setRequestAlert] = useState<string | null>(null);
  const [messagingId, setMessagingId] = useState<string | null>(null);

  async function handleMessageFriend(friend: PublicUser): Promise<void> {
    if (messagingId !== null) return;
    setMessagingId(friend.id);
    try {
      await onMessageFriend(friend);
    } finally {
      setMessagingId(null);
    }
  }

  const [removeTarget, setRemoveTarget] = useState<PublicUser | null>(null);
  const [removeBusy, setRemoveBusy] = useState(false);
  const [removeError, setRemoveError] = useState<string | null>(null);

  const [blockTarget, setBlockTarget] = useState<PublicUser | null>(null);
  const [blockBusy, setBlockBusy] = useState(false);
  const [blockError, setBlockError] = useState<string | null>(null);

  const [unblockBusy, setUnblockBusy] = useState<string | null>(null);
  const [blockedErrors, setBlockedErrors] = useState<Record<string, string>>({});

  const presenceFor = (userId: string): PresenceStatus => {
    if (!browserOnline || realtimeStatus !== 'connected') return 'unknown';
    return onlineUserIds.has(userId) ? 'online' : 'offline';
  };

  const friendInVoice = (userId: string): boolean =>
    Object.values(voiceStates).some((list) =>
      list.some((participant) => participant.user_id === userId || participant.identity === userId),
    );

  const isAvailable = (userId: string): boolean => presenceFor(userId) === 'online' || friendInVoice(userId);
  const onlineFriends = friends.friends.filter((friend) => isAvailable(friend.id));

  // Reset per-tab transient alerts when the filter changes.
  useEffect(() => {
    setRequestAlert(null);
    setBlockedErrors({});
  }, [tab]);

  // If a friendship disappears remotely while its remove-confirm is open, close it.
  useEffect(() => {
    if (!removeTarget) return;
    if (friends.friendsStatus === 'ready' && !friends.friends.some((item) => item.id === removeTarget.id)) {
      setRemoveTarget(null);
      setRemoveError(null);
      setRemoveBusy(false);
    }
  }, [removeTarget, friends.friends, friends.friendsStatus]);

  function changeTab(next: FriendsTab): void {
    onTabChange(next);
    setRequestAlert(null);
    setBlockedErrors({});
  }

  const incomingCount = friends.requests.incoming.length;
  const outgoingCount = friends.requests.outgoing.length;

  async function handleAccept(request: FriendRequest): Promise<void> {
    if (pendingRequest) return;
    setPendingRequest({ id: request.id, action: 'accept' });
    setRequestAlert(null);
    try {
      await friends.acceptRequest(request.id);
    } catch (err) {
      if (isSessionExpiredError(err)) return;
      const copy = describeFriendRequestActionError(err);
      setRequestAlert(copy.message);
      if (copy.stale) void friends.refreshAll(true);
    } finally {
      setPendingRequest(null);
    }
  }

  async function handleDecline(request: FriendRequest): Promise<void> {
    if (pendingRequest) return;
    setPendingRequest({ id: request.id, action: 'decline' });
    setRequestAlert(null);
    try {
      await friends.declineRequest(request.id);
    } catch (err) {
      if (isSessionExpiredError(err)) return;
      const copy = describeFriendRequestActionError(err);
      setRequestAlert(copy.message);
      if (copy.stale) void friends.refreshAll(true);
    } finally {
      setPendingRequest(null);
    }
  }

  async function confirmRemove(): Promise<void> {
    if (!removeTarget || removeBusy) return;
    setRemoveBusy(true);
    setRemoveError(null);
    try {
      await friends.removeFriend(removeTarget);
      setRemoveTarget(null);
    } catch (err) {
      if (isSessionExpiredError(err)) return;
      setRemoveError(describeFriendActionError(err, "Couldn't remove that friend. Try again."));
    } finally {
      setRemoveBusy(false);
    }
  }

  async function confirmBlock(): Promise<void> {
    if (!blockTarget || blockBusy) return;
    setBlockBusy(true);
    setBlockError(null);
    try {
      await friends.blockUser(blockTarget);
      setBlockTarget(null);
      if (removeTarget && removeTarget.id === blockTarget.id) {
        setRemoveTarget(null);
        setRemoveError(null);
      }
    } catch (err) {
      if (isSessionExpiredError(err)) return;
      setBlockError(describeFriendActionError(err, "Couldn't block that user. Try again."));
    } finally {
      setBlockBusy(false);
    }
  }

  async function handleUnblock(target: PublicUser): Promise<void> {
    if (unblockBusy !== null) return;
    setUnblockBusy(target.id);
    setBlockedErrors((current) => {
      const next = { ...current };
      delete next[target.id];
      return next;
    });
    try {
      await friends.unblockUser(target);
    } catch (err) {
      if (isSessionExpiredError(err)) return;
      setBlockedErrors((current) => ({
        ...current,
        [target.id]: describeFriendActionError(err, "Couldn't unblock that user. Try again."),
      }));
    } finally {
      setUnblockBusy(null);
    }
  }

  function renderFriendRows(list: PublicUser[]): ReactNode {
    return (
      <>
        {friends.friendsStatus === 'loading' ? <FriendsSkeleton label="Loading friends…" rows={5} /> : null}

        {friends.friendsStatus === 'error' ? (
          <ErrorState
            {...describeFriendsLoadFailure(friends.friendsError, 'friends')}
            onRetry={friends.retryFriends}
            headingLevel={3}
          />
        ) : null}

        {friends.friendsStatus === 'ready' && list.length === 0 ? (
          tab === 'online' ? (
            <EmptyState
              title="No one's online right now"
              body="When a friend comes online, they'll appear here."
              headingLevel={3}
            />
          ) : (
            <EmptyState
              title="No friends yet"
              body={`Search for someone by their Vimto username above, or share your username @${user.username} so they can find you.`}
              headingLevel={3}
            />
          )
        ) : null}

        {friends.friendsStatus === 'ready' && list.length > 0 ? (
          <ul className="friend-list" aria-label={tab === 'online' ? 'Online friends' : 'Friends'}>
            {list.map((friend) => {
              const status = presenceFor(friend.id);
              const inVoice = friendInVoice(friend.id);
              const online = isAvailable(friend.id);
              const statusText = inVoice ? 'In voice' : status === 'online' ? 'Online' : status === 'offline' ? 'Offline' : 'Unknown';
              return (
                <li key={friend.id} className="friend-row">
                  <Avatar name={friend.display_name} url={friend.avatar_url} size="md" />
                  <div className="friend-row__identity">
                    <div className="friend-row__line">
                      <span className="friend-row__name" title={friend.display_name}>
                        {friend.display_name}
                      </span>
                      <span className="friend-row__username" title={`@${friend.username}`}>
                        @{friend.username}
                      </span>
                    </div>
                    <span className={online ? 'friend-row__status friend-row__status--online' : 'friend-row__status'}>
                      <span className="friend-row__status-dot" aria-hidden="true" />
                      {statusText}
                    </span>
                  </div>
                  <div className="friend-row__actions">
                    <Button
                      type="button"
                      variant="ghost"
                      size="sm"
                      iconLeft="message-square"
                      aria-label={`Message @${friend.username}`}
                      title={`Message ${friend.display_name}`}
                      loading={messagingId === friend.id}
                      loadingLabel="Opening…"
                      disabled={messagingId !== null && messagingId !== friend.id}
                      className="friend-row__action friend-row__action--message"
                      onClick={() => void handleMessageFriend(friend)}
                    >
                      Message
                    </Button>
                    <Button
                      type="button"
                      variant="ghost"
                      size="sm"
                      iconLeft="phone"
                      aria-label={`Call @${friend.username}`}
                      title={callButtonTitle('Voice call')}
                      disabled={callsBlocked}
                      className="friend-row__action"
                      onClick={() => void calls.startCall(friend, false)}
                    >
                      Voice
                    </Button>
                    <Button
                      type="button"
                      variant="ghost"
                      size="sm"
                      iconLeft="video"
                      aria-label={`Video call @${friend.username}`}
                      title={callButtonTitle('Video call')}
                      disabled={callsBlocked}
                      className="friend-row__action"
                      onClick={() => void calls.startCall(friend, true)}
                    >
                      Video
                    </Button>
                    <Menu
                      label={`Actions for @${friend.username}`}
                      align="end"
                      items={[
                        {
                          id: 'remove',
                          label: 'Remove friend',
                          icon: 'user-x',
                          onSelect: () => {
                            setRemoveError(null);
                            setRemoveTarget(friend);
                          },
                        },
                        {
                          id: 'block',
                          label: 'Block',
                          icon: 'ban',
                          tone: 'danger',
                          separatorBefore: true,
                          onSelect: () => {
                            setBlockError(null);
                            setBlockTarget(friend);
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
                            className="icon-btn icon-btn--ghost icon-btn--sm friend-row__menu"
                            aria-label={`More actions for @${friend.username}`}
                            title="More actions"
                          >
                            <Icon name="more-horizontal" size={18} />
                          </button>
                        );
                      }}
                    />
                  </div>
                </li>
              );
            })}
          </ul>
        ) : null}
      </>
    );
  }

  const subtitles: Record<FriendsTab, string> = {
    friends:
      friends.friends.length === 0
        ? 'Add friends by username to start a circle'
        : `${friends.friends.length} ${friends.friends.length === 1 ? 'friend' : 'friends'} in your circle`,
    online:
      onlineFriends.length === 0
        ? 'No friends online right now'
        : `${onlineFriends.length} ${onlineFriends.length === 1 ? 'friend' : 'friends'} available right now`,
    requests:
      incomingCount + outgoingCount === 0
        ? 'No pending requests'
        : `${incomingCount} incoming · ${outgoingCount} outgoing`,
    blocked: friends.blocks.length === 0 ? 'Nobody blocked' : `${friends.blocks.length} blocked`,
  };
  const titles: Record<FriendsTab, string> = {
    friends: 'People',
    online: 'Online',
    requests: 'Requests',
    blocked: 'Blocked',
  };

  const rootClass = compact ? 'friends friends--compact' : 'friends';

  return (
    <div className={rootClass}>
      <header className="friends-header">
        <div className="friends-header__text">
          <h1 className="friends-header__title">{titles[tab]}</h1>
          <p className="friends-header__subtitle">{subtitles[tab]}</p>
        </div>
        {tab === 'requests' && incomingCount > 0 ? (
          <span className="friends-header__badge" aria-label={`${incomingCount} pending friend requests`}>
            <Icon name="clock" size={14} />
            {incomingCount} pending
          </span>
        ) : null}
      </header>

      {compact ? (
        <nav className="friends-filters" aria-label="Friends filters">
          {FILTERS.map((filter) => {
            const active = tab === filter.id;
            let count: number | null = null;
            if (filter.id === 'requests') count = incomingCount;
            else if (filter.id === 'online') count = onlineFriends.length;
            return (
              <button
                key={filter.id}
                type="button"
                className={active ? 'friends-filter friends-filter--active' : 'friends-filter'}
                aria-current={active ? 'page' : undefined}
                onClick={() => changeTab(filter.id)}
              >
                {filter.label}
                {count !== null && count > 0 ? (
                  <span className={filter.id === 'requests' ? 'friends-filter__badge' : 'friends-filter__count'}>
                    {capCount(count)}
                  </span>
                ) : null}
              </button>
            );
          })}
        </nav>
      ) : null}

      <div className="friends-body">
        <div
          className="friends__panel"
          role="tabpanel"
          id={`friends-panel-${tab}`}
          aria-label={titles[tab]}
        >
          {tab === 'friends' ? (
            <div className="friends-tab">
              <AddFriendSearch
                friends={friends.friends}
                requests={friends.requests}
                onSendRequest={friends.sendRequest}
                onRefresh={() => friends.refreshAll(true)}
                onNavigateRequests={() => changeTab('requests')}
              />

              <section className="friends-list-section" aria-labelledby="friends-list-title">
                <div className="friends-section-head">
                  <h2 id="friends-list-title" className="friends-section-title">
                    Friends
                  </h2>
                </div>
                {renderFriendRows(friends.friends)}
              </section>
            </div>
          ) : null}

          {tab === 'online' ? (
            <div className="friends-tab">
              <section className="friends-list-section" aria-labelledby="online-list-title">
                <div className="friends-section-head">
                  <h2 id="online-list-title" className="friends-section-title">
                    Available now
                  </h2>
                </div>
                {renderFriendRows(onlineFriends)}
              </section>
            </div>
          ) : null}

          {tab === 'requests' ? (
            <div className="friends-tab friends-requests">
              {requestAlert ? (
                <Alert tone="danger" icon="triangle-alert" role="alert" className="friends-alert">
                  <p>{requestAlert}</p>
                </Alert>
              ) : null}

              {friends.requestsStatus === 'loading' ? <FriendsSkeleton label="Loading friend requests…" rows={4} /> : null}

              {friends.requestsStatus === 'error' ? (
                <ErrorState
                  {...describeFriendsLoadFailure(friends.requestsError, 'requests')}
                  onRetry={friends.retryRequests}
                  headingLevel={3}
                />
              ) : null}

              {friends.requestsStatus === 'ready' ? (
                <>
                  <RequestsSection
                    id="incoming"
                    title={incomingCount > 0 ? `Incoming (${incomingCount})` : 'Incoming'}
                    emptyTitle="No incoming requests"
                    emptyBody="When someone asks to be your friend, it'll show up here."
                    isEmpty={friends.requests.incoming.length === 0}
                  >
                    {friends.requests.incoming.map((request) => {
                      const isAccepting = pendingRequest?.id === request.id && pendingRequest.action === 'accept';
                      const isDeclining = pendingRequest?.id === request.id && pendingRequest.action === 'decline';
                      return (
                        <li key={request.id} className="request-row">
                          <Avatar name={request.from.display_name} url={request.from.avatar_url} size="md" />
                          <div className="request-row__identity">
                            <div className="request-row__meta">
                              <span className="request-row__name">{request.from.display_name}</span>
                              <time
                                className="request-row__time type-mono"
                                dateTime={request.created_at}
                                title={formatRequestFull(request.created_at)}
                              >
                                {formatRequestDate(request.created_at)}
                              </time>
                            </div>
                            <span className="request-row__username">@{request.from.username}</span>
                            <span className="request-row__copy">Wants to be friends</span>
                          </div>
                          <PresenceIndicator status={presenceFor(request.from.id)} className="request-row__presence" />
                          <div className="request-row__actions">
                            <Button
                              type="button"
                              variant="primary"
                              size="sm"
                              iconLeft="check"
                              loading={isAccepting}
                              loadingLabel="Accepting…"
                              disabled={pendingRequest !== null && !isAccepting}
                              aria-label={`Accept friend request from ${request.from.display_name}`}
                              onClick={() => void handleAccept(request)}
                            >
                              Accept
                            </Button>
                            <Button
                              type="button"
                              variant="secondary"
                              size="sm"
                              loading={isDeclining}
                              loadingLabel="Declining…"
                              disabled={pendingRequest !== null && !isDeclining}
                              aria-label={`Decline friend request from ${request.from.display_name}`}
                              onClick={() => void handleDecline(request)}
                            >
                              Decline
                            </Button>
                            <Menu
                              label={`Actions for @${request.from.username}`}
                              align="end"
                              items={[
                                {
                                  id: 'block',
                                  label: 'Block',
                                  icon: 'ban',
                                  tone: 'danger',
                                  onSelect: () => {
                                    setBlockError(null);
                                    setBlockTarget(request.from);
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
                                    className="icon-btn icon-btn--ghost icon-btn--sm request-row__menu"
                                    aria-label={`More actions for @${request.from.username}`}
                                    title="More actions"
                                  >
                                    <Icon name="more-horizontal" size={18} />
                                  </button>
                                );
                              }}
                            />
                          </div>
                        </li>
                      );
                    })}
                  </RequestsSection>

                  <RequestsSection
                    id="outgoing"
                    title={outgoingCount > 0 ? `Outgoing (${outgoingCount})` : 'Outgoing'}
                    emptyTitle="No outgoing requests"
                    emptyBody="Search for someone on the People tab to send them a request."
                    isEmpty={friends.requests.outgoing.length === 0}
                  >
                    {friends.requests.outgoing.map((request) => (
                      <li key={request.id} className="request-row request-row--outgoing">
                        <Avatar name={request.to.display_name} url={request.to.avatar_url} size="md" />
                        <div className="request-row__identity">
                          <div className="request-row__meta">
                            <span className="request-row__name">{request.to.display_name}</span>
                            <time
                              className="request-row__time type-mono"
                              dateTime={request.created_at}
                              title={formatRequestFull(request.created_at)}
                            >
                              {formatRequestDate(request.created_at)}
                            </time>
                          </div>
                          <span className="request-row__username">@{request.to.username}</span>
                          <span className="request-row__copy">Waiting for @{request.to.username} to accept.</span>
                        </div>
                        <PresenceIndicator status={presenceFor(request.to.id)} className="request-row__presence" />
                        <div className="request-row__status">
                          <span className="badge friend-pending-badge">
                            <Icon name="clock" size={12} />
                            Pending
                          </span>
                        </div>
                      </li>
                    ))}
                  </RequestsSection>
                </>
              ) : null}
            </div>
          ) : null}

          {tab === 'blocked' ? (
            <div className="friends-tab friends-blocked">
              {friends.blocksStatus === 'loading' ? <FriendsSkeleton label="Loading blocked users…" rows={3} /> : null}

              {friends.blocksStatus === 'error' ? (
                <ErrorState
                  {...describeFriendsLoadFailure(friends.blocksError, 'blocks')}
                  onRetry={friends.retryBlocks}
                  headingLevel={3}
                />
              ) : null}

              {friends.blocksStatus === 'ready' && friends.blocks.length === 0 ? (
                <EmptyState
                  title="You haven't blocked anyone."
                  body="People you block can't send you friend requests or find you in search."
                  headingLevel={3}
                />
              ) : null}

              {friends.blocksStatus === 'ready' && friends.blocks.length > 0 ? (
                <ul className="friend-list blocked-list" aria-label="Blocked users">
                  {friends.blocks.map((blocked) => {
                    const rowError = blockedErrors[blocked.id];
                    const busy = unblockBusy === blocked.id;
                    return (
                      <li key={blocked.id} className="friend-row friend-row--blocked">
                        <Avatar name={blocked.display_name} url={blocked.avatar_url} size="md" />
                        <div className="friend-row__identity">
                          <div className="friend-row__line">
                            <span className="friend-row__name" title={blocked.display_name}>
                              {blocked.display_name}
                            </span>
                            <span className="friend-row__username" title={`@${blocked.username}`}>
                              @{blocked.username}
                            </span>
                          </div>
                          {rowError ? (
                            <p className="friend-row__error" role="alert">
                              <Icon name="circle-alert" size={16} />
                              <span>{rowError}</span>
                            </p>
                          ) : null}
                        </div>
                        <div className="friend-row__actions">
                          <Button
                            type="button"
                            variant="secondary"
                            size="sm"
                            iconLeft="user-check"
                            loading={busy}
                            loadingLabel="Unblocking…"
                            disabled={unblockBusy !== null && !busy}
                            aria-label={`Unblock @${blocked.username}`}
                            onClick={() => void handleUnblock(blocked)}
                          >
                            Unblock
                          </Button>
                        </div>
                      </li>
                    );
                  })}
                </ul>
              ) : null}
            </div>
          ) : null}
        </div>
      </div>

      <ConfirmDialog
        open={removeTarget !== null}
        title={removeTarget ? `Remove @${removeTarget.username}?` : 'Remove friend?'}
        body="They'll be removed from your friends list. You can send a new request later."
        confirmLabel="Remove friend"
        loadingLabel="Removing…"
        icon="user-x"
        busy={removeBusy}
        error={removeError}
        onCancel={() => {
          if (removeBusy) return;
          setRemoveTarget(null);
          setRemoveError(null);
        }}
        onConfirm={() => void confirmRemove()}
      />

      <ConfirmDialog
        open={blockTarget !== null}
        title={blockTarget ? `Block @${blockTarget.username}?` : 'Block user?'}
        body="They won't be able to send you friend requests, and you'll both be hidden from each other's search. This also removes any friendship or pending request."
        confirmLabel="Block"
        loadingLabel="Blocking…"
        icon="ban"
        busy={blockBusy}
        error={blockError}
        onCancel={() => {
          if (blockBusy) return;
          setBlockTarget(null);
          setBlockError(null);
        }}
        onConfirm={() => void confirmBlock()}
      />
    </div>
  );
}

function FriendsSkeleton({ label, rows }: { label: string; rows: number }) {
  return (
    <div className="friends-skeleton" role="status" aria-live="polite">
      <span className="visually-hidden">{label}</span>
      {Array.from({ length: rows }, (_, index) => (
        <div key={index} className="friend-skeleton-row" aria-hidden="true">
          <span className="skeleton friend-skeleton-row__avatar" />
          <div className="friend-skeleton-row__lines">
            <span className="skeleton" style={{ width: `${46 - (index % 3) * 6}%`, height: 12 }} />
            <span className="skeleton" style={{ width: '28%', height: 10 }} />
          </div>
          <span className="skeleton friend-skeleton-row__action" />
        </div>
      ))}
    </div>
  );
}

function RequestsSection({
  id,
  title,
  emptyTitle,
  emptyBody,
  isEmpty,
  children,
}: {
  id: string;
  title: string;
  emptyTitle: string;
  emptyBody: string;
  isEmpty: boolean;
  children: ReactNode;
}) {
  return (
    <section className="friends-list-section" aria-labelledby={`requests-${id}-title`}>
      <div className="friends-section-head">
        <h3 id={`requests-${id}-title`} className="friends-section-title">
          {title}
        </h3>
      </div>
      {isEmpty ? (
        <div className="friends-empty-note">
          <p className="friends-empty-note__title">{emptyTitle}</p>
          <p className="friends-empty-note__body">{emptyBody}</p>
        </div>
      ) : (
        <ul className="request-list" aria-label={title}>
          {children}
        </ul>
      )}
    </section>
  );
}
