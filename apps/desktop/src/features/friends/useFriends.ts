// Friends state for Phase 5: accepted friends, pending requests (incoming +
// outgoing), blocks and user-search support. Lives at the workspace level so
// the pending incoming count feeds the rail/compact badge even while another
// view is active. REST is the source of truth; WebSocket events refresh lists
// silently and only the recipient-only `friend.request.created` event raises a
// toast (local actions already give their own feedback). Lists are refetched on
// every realtime `ready` (initial connect and reconnects).

import { useCallback, useEffect, useRef, useState } from 'react';
import type { PublicUser } from '../../lib/auth-api';
import {
  acceptFriendRequest,
  blockUser as apiBlockUser,
  declineFriendRequest,
  listBlocks,
  listFriendRequests,
  listFriends,
  removeFriend as apiRemoveFriend,
  sendFriendRequest as apiSendFriendRequest,
  unblockUser as apiUnblockUser,
  type FriendRequest,
  type FriendRequests,
} from '../../lib/friends-api';
import type { ToastTone } from '../../components/Toast';
import { isAbortError, isSessionExpiredError } from '../auth/error-copy';
import { playSound } from '../../lib/sounds';
import { useRealtime } from '../realtime/RealtimeProvider';

export type FriendsTab = 'friends' | 'online' | 'requests' | 'blocked';
export type FriendsLoadStatus = 'loading' | 'ready' | 'error';

/** Active Friends tab remembered in memory only, per user. */
let memoryFriendsTab: { userId: string; tab: FriendsTab } | null = null;

export function readMemoryFriendsTab(userId: string): FriendsTab {
  return memoryFriendsTab && memoryFriendsTab.userId === userId ? memoryFriendsTab.tab : 'friends';
}

export function writeMemoryFriendsTab(userId: string, tab: FriendsTab): void {
  memoryFriendsTab = { userId, tab };
}

const EMPTY_REQUESTS: FriendRequests = { incoming: [], outgoing: [] };

function sortUsersByName(list: PublicUser[]): PublicUser[] {
  return [...list].sort((a, b) => a.username.localeCompare(b.username));
}

export function useFriends(userId: string, pushToast: (tone: ToastTone, message: string) => void) {
  const { subscribe, readyGeneration } = useRealtime();
  const pushToastRef = useRef(pushToast);
  pushToastRef.current = pushToast;
  const mountedRef = useRef(true);

  const [friends, setFriends] = useState<PublicUser[]>([]);
  const friendsLoadedRef = useRef(false);
  const [friendsStatus, setFriendsStatus] = useState<FriendsLoadStatus>('loading');
  const [friendsError, setFriendsError] = useState<unknown>(null);

  const [requests, setRequests] = useState<FriendRequests>(EMPTY_REQUESTS);
  const requestsLoadedRef = useRef(false);
  const [requestsStatus, setRequestsStatus] = useState<FriendsLoadStatus>('loading');
  const [requestsError, setRequestsError] = useState<unknown>(null);

  const [blocks, setBlocks] = useState<PublicUser[]>([]);
  const blocksLoadedRef = useRef(false);
  const [blocksStatus, setBlocksStatus] = useState<FriendsLoadStatus>('loading');
  const [blocksError, setBlocksError] = useState<unknown>(null);

  const friendsReqId = useRef(0);
  const requestsReqId = useRef(0);
  const blocksReqId = useRef(0);
  const friendsAbort = useRef<AbortController | null>(null);
  const requestsAbort = useRef<AbortController | null>(null);
  const blocksAbort = useRef<AbortController | null>(null);

  const loadFriends = useCallback(async (silent = false): Promise<PublicUser[] | null> => {
    const reqId = ++friendsReqId.current;
    friendsAbort.current?.abort();
    const controller = new AbortController();
    friendsAbort.current = controller;
    const showLoading = !silent || !friendsLoadedRef.current;
    if (showLoading) {
      setFriendsStatus('loading');
      setFriendsError(null);
    }
    try {
      const list = await listFriends(controller.signal);
      if (reqId !== friendsReqId.current || !mountedRef.current) return null;
      friendsLoadedRef.current = true;
      setFriends(list);
      setFriendsStatus('ready');
      setFriendsError(null);
      return list;
    } catch (err) {
      if (reqId !== friendsReqId.current || isAbortError(err) || isSessionExpiredError(err)) return null;
      if (silent && friendsLoadedRef.current) return null;
      setFriendsError(err);
      setFriendsStatus('error');
      return null;
    }
  }, []);

  const loadRequests = useCallback(async (silent = false): Promise<FriendRequests | null> => {
    const reqId = ++requestsReqId.current;
    requestsAbort.current?.abort();
    const controller = new AbortController();
    requestsAbort.current = controller;
    const showLoading = !silent || !requestsLoadedRef.current;
    if (showLoading) {
      setRequestsStatus('loading');
      setRequestsError(null);
    }
    try {
      const list = await listFriendRequests(controller.signal);
      if (reqId !== requestsReqId.current || !mountedRef.current) return null;
      requestsLoadedRef.current = true;
      setRequests(list);
      setRequestsStatus('ready');
      setRequestsError(null);
      return list;
    } catch (err) {
      if (reqId !== requestsReqId.current || isAbortError(err) || isSessionExpiredError(err)) return null;
      if (silent && requestsLoadedRef.current) return null;
      setRequestsError(err);
      setRequestsStatus('error');
      return null;
    }
  }, []);

  const loadBlocks = useCallback(async (silent = false): Promise<PublicUser[] | null> => {
    const reqId = ++blocksReqId.current;
    blocksAbort.current?.abort();
    const controller = new AbortController();
    blocksAbort.current = controller;
    const showLoading = !silent || !blocksLoadedRef.current;
    if (showLoading) {
      setBlocksStatus('loading');
      setBlocksError(null);
    }
    try {
      const list = await listBlocks(controller.signal);
      if (reqId !== blocksReqId.current || !mountedRef.current) return null;
      blocksLoadedRef.current = true;
      setBlocks(list);
      setBlocksStatus('ready');
      setBlocksError(null);
      return list;
    } catch (err) {
      if (reqId !== blocksReqId.current || isAbortError(err) || isSessionExpiredError(err)) return null;
      if (silent && blocksLoadedRef.current) return null;
      setBlocksError(err);
      setBlocksStatus('error');
      return null;
    }
  }, []);

  const refreshAll = useCallback(
    async (silent = true): Promise<void> => {
      await Promise.allSettled([loadFriends(silent), loadRequests(silent), loadBlocks(silent)]);
    },
    [loadBlocks, loadFriends, loadRequests],
  );

  const loadFriendsRef = useRef(loadFriends);
  const loadRequestsRef = useRef(loadRequests);
  const loadBlocksRef = useRef(loadBlocks);
  loadFriendsRef.current = loadFriends;
  loadRequestsRef.current = loadRequests;
  loadBlocksRef.current = loadBlocks;

  // Initial load and cleanup.
  useEffect(() => {
    mountedRef.current = true;
    friendsLoadedRef.current = false;
    requestsLoadedRef.current = false;
    blocksLoadedRef.current = false;
    setFriendsStatus('loading');
    setRequestsStatus('loading');
    setBlocksStatus('loading');
    void loadFriends(false);
    void loadRequests(false);
    void loadBlocks(false);
    return () => {
      mountedRef.current = false;
      friendsAbort.current?.abort();
      requestsAbort.current?.abort();
      blocksAbort.current?.abort();
    };
  }, [userId, loadFriends, loadRequests, loadBlocks]);

  // Reconcile lists on every realtime ready (connect/reconnect).
  const lastReadyGenRef = useRef(readyGeneration);
  useEffect(() => {
    if (readyGeneration === lastReadyGenRef.current) return;
    lastReadyGenRef.current = readyGeneration;
    void refreshAll(true);
  }, [readyGeneration, refreshAll]);

  // WebSocket events: silent refresh except recipient-only request toast.
  // Dedupe repeated request events for a few seconds (re-opened declined rows
  // reuse the same request id, so a long-lived id set would hide a later toast).
  const seenRequestEventsRef = useRef<Map<string, number>>(new Map());
  const seenFriendshipEventsRef = useRef<Map<string, number>>(new Map());
  useEffect(() => {
    return subscribe((event) => {
      if (event.type === 'friend.request.created') {
        if (event.toUserId !== userId || event.fromUserId === userId) return;
        const now = Date.now();
        const seenAt = seenRequestEventsRef.current.get(event.id);
        if (seenAt !== undefined && now - seenAt < 5000) return;
        seenRequestEventsRef.current.set(event.id, now);
        if (seenRequestEventsRef.current.size > 200) {
          for (const [id, seenAt] of seenRequestEventsRef.current) {
            if (now - seenAt > 60_000) seenRequestEventsRef.current.delete(id);
          }
        }
        playSound('friend.request');
        void (async () => {
          const list = await loadRequestsRef.current(true);
          if (!list) return;
          const incoming = list.incoming.find(
            (request) => request.id === event.id || request.from.id === event.fromUserId,
          );
          if (incoming) {
            pushToastRef.current('info', `${incoming.from.display_name} sent you a friend request.`);
          }
        })();
      } else if (event.type === 'friendship.created' || event.type === 'friendship.removed') {
        if (event.type === 'friendship.created') {
          const friendship = event.friendship;
          const isOurRequestAccepted =
            friendship.requested_by === userId &&
            (friendship.user_a === userId || friendship.user_b === userId);
          if (isOurRequestAccepted) {
            const now = Date.now();
            const seenAt = seenFriendshipEventsRef.current.get(friendship.id);
            if (seenAt === undefined || now - seenAt >= 5000) {
              seenFriendshipEventsRef.current.set(friendship.id, now);
              if (seenFriendshipEventsRef.current.size > 200) {
                for (const [id, at] of seenFriendshipEventsRef.current) {
                  if (now - at > 60_000) seenFriendshipEventsRef.current.delete(id);
                }
              }
              playSound('friend.accepted');
            }
          }
        }
        // Local actions already gave feedback; refresh silently so both sides
        // (and multiple connections) reconcile without duplicate toasts.
        void Promise.all([
          loadFriendsRef.current(true),
          loadRequestsRef.current(true),
          loadBlocksRef.current(true),
        ]);
      }
    });
  }, [subscribe, userId]);

  // ---- local actions (throw on failure so views can show mapped copy) ----

  const sendRequest = useCallback(
    async (targetUserId: string): Promise<FriendRequest> => {
      const request = await apiSendFriendRequest(targetUserId);
      if (mountedRef.current) {
        setRequests((current) => ({
          incoming: current.incoming,
          outgoing: current.outgoing.some((item) => item.id === request.id)
            ? current.outgoing
            : [request, ...current.outgoing],
        }));
      }
      void loadRequests(true);
      return request;
    },
    [loadRequests],
  );

  const acceptRequest = useCallback(
    async (requestId: string): Promise<PublicUser> => {
      const friend = await acceptFriendRequest(requestId);
      if (mountedRef.current) {
        setRequests((current) => ({
          incoming: current.incoming.filter((item) => item.id !== requestId),
          outgoing: current.outgoing.filter((item) => item.id !== requestId),
        }));
        setFriends((current) =>
          current.some((item) => item.id === friend.id) ? current : sortUsersByName([...current, friend]),
        );
      }
      pushToastRef.current('success', `You and @${friend.username} are now friends.`);
      void loadFriends(true);
      void loadRequests(true);
      return friend;
    },
    [loadFriends, loadRequests],
  );

  const declineRequest = useCallback(
    async (requestId: string): Promise<void> => {
      await declineFriendRequest(requestId);
      if (mountedRef.current) {
        setRequests((current) => ({
          incoming: current.incoming.filter((item) => item.id !== requestId),
          outgoing: current.outgoing.filter((item) => item.id !== requestId),
        }));
      }
      pushToastRef.current('info', 'Request declined.');
      void loadRequests(true);
    },
    [loadRequests],
  );

  const removeFriend = useCallback(
    async (friend: PublicUser): Promise<void> => {
      await apiRemoveFriend(friend.id);
      if (mountedRef.current) {
        setFriends((current) => current.filter((item) => item.id !== friend.id));
        setRequests((current) => ({
          incoming: current.incoming.filter((item) => item.from.id !== friend.id),
          outgoing: current.outgoing.filter((item) => item.to.id !== friend.id),
        }));
      }
      pushToastRef.current('info', `Removed @${friend.username}.`);
      void loadFriends(true);
      void loadRequests(true);
    },
    [loadFriends, loadRequests],
  );

  const blockUser = useCallback(
    async (target: PublicUser): Promise<void> => {
      await apiBlockUser(target.id);
      if (mountedRef.current) {
        setFriends((current) => current.filter((item) => item.id !== target.id));
        setRequests((current) => ({
          incoming: current.incoming.filter((item) => item.from.id !== target.id && item.to.id !== target.id),
          outgoing: current.outgoing.filter((item) => item.from.id !== target.id && item.to.id !== target.id),
        }));
        if (blocksLoadedRef.current) {
          setBlocks((current) =>
            current.some((item) => item.id === target.id) ? current : sortUsersByName([...current, target]),
          );
        }
      }
      pushToastRef.current('success', `Blocked @${target.username}.`);
      void loadFriends(true);
      void loadRequests(true);
      void loadBlocks(true);
    },
    [loadBlocks, loadFriends, loadRequests],
  );

  const unblockUser = useCallback(
    async (target: PublicUser): Promise<void> => {
      await apiUnblockUser(target.id);
      if (mountedRef.current) {
        setBlocks((current) => current.filter((item) => item.id !== target.id));
      }
      pushToastRef.current('success', `Unblocked @${target.username}.`);
      void loadBlocks(true);
    },
    [loadBlocks],
  );

  const retryFriends = useCallback((): void => {
    void loadFriends(false);
  }, [loadFriends]);
  const retryRequests = useCallback((): void => {
    void loadRequests(false);
  }, [loadRequests]);
  const retryBlocks = useCallback((): void => {
    void loadBlocks(false);
  }, [loadBlocks]);

  return {
    friends,
    friendsStatus,
    friendsError,
    requests,
    requestsStatus,
    requestsError,
    blocks,
    blocksStatus,
    blocksError,
    pendingIncoming: requests.incoming.length,
    retryFriends,
    retryRequests,
    retryBlocks,
    refreshAll,
    sendRequest,
    acceptRequest,
    declineRequest,
    removeFriend,
    blockUser,
    unblockUser,
  };
}

export type FriendsController = ReturnType<typeof useFriends>;
