// Phase 2 workspace state: communities list, selected community/channel, and the
// channels of the selected community. All data lives in memory only.
//
// Race safety: every list/channel fetch increments a generation counter and
// aborts the previous request, so switching communities quickly or pressing
// retry twice can never let a stale response overwrite the current selection.
// A 404 while loading channels means the community is gone (deleted or the
// user was removed): the community is dropped from the rail and a notice is
// shown after falling back to the next community (or the empty state).

import { useCallback, useEffect, useRef, useState } from 'react';
import { ApiError } from '../../lib/api';
import {
  createChannel as apiCreateChannel,
  createCommunity as apiCreateCommunity,
  deleteChannel as apiDeleteChannel,
  deleteCommunity as apiDeleteCommunity,
  getCommunity as apiGetCommunity,
  joinCommunity as apiJoinCommunity,
  listChannels,
  listCommunities,
  removeMember as apiRemoveMember,
  updateChannel as apiUpdateChannel,
  updateCommunity as apiUpdateCommunity,
  type Channel,
  type Community,
  type CreateChannelInput,
  type CreateCommunityInput,
  type UpdateChannelPatch,
  type UpdateCommunityPatch,
} from '../../lib/communities-api';
import {
  listMessages as apiListMessages,
  markChannelRead as apiMarkChannelRead,
  type ChannelRead,
} from '../../lib/messages-api';
import type { ReadySnapshot, RealtimeClientEvent } from '../../lib/realtime';
import { useToasts } from '../../components/Toast';
import { describeActionError, isAbortError, isSessionExpiredError } from '../auth/error-copy';
import { useRealtime } from '../realtime/RealtimeProvider';

function compareIds(a: string, b: string): number {
  if (a < b) return -1;
  if (a > b) return 1;
  return 0;
}

function compareChannels(a: Channel, b: Channel): number {
  const rank = (channel: Channel): number => (channel.kind === 'text' ? 0 : 1);
  if (rank(a) !== rank(b)) return rank(a) - rank(b);
  if (a.position !== b.position) return a.position - b.position;
  const created = a.created_at.localeCompare(b.created_at);
  if (created !== 0) return created;
  return compareIds(a.id, b.id);
}

function sortChannels(list: Channel[]): Channel[] {
  return [...list].sort(compareChannels);
}

export type LoadStatus = 'idle' | 'loading' | 'ready' | 'error';

export interface WorkspaceNotice {
  id: number;
  tone: 'info' | 'warning';
  message: string;
}

/** Last-selected community is remembered in memory only (per signed-in user). */
let memoryLastSelection: { userId: string; communityId: string } | null = null;

interface ChannelsFetchOptions {
  /** Clear the current list and selection before fetching (community switch). */
  clear?: boolean;
  /**
   * Selection rule after the fetch:
   *   string → select that id; null → clear selection; undefined → keep the
   *   current selection if still valid, otherwise open the first text channel.
   */
  selectAfter?: string | null;
  /** Keep the current ready view while refetching (post-mutation refresh). */
  silent?: boolean;
  /**
   * Whether a community with no current channel selection opens its first text
   * channel automatically (default true). Compact community-list selection
   * passes false so the channel list screen is shown first.
   */
  autoSelectFirstText?: boolean;
}

export function useWorkspace(
  userId: string,
  options: { autoSelectFirstCommunity?: boolean } = {},
) {
  const autoSelectFirstCommunityRef = useRef(options.autoSelectFirstCommunity ?? true);
  autoSelectFirstCommunityRef.current = options.autoSelectFirstCommunity ?? true;
  const [communities, setCommunities] = useState<Community[]>([]);
  const communitiesRef = useRef<Community[]>([]);
  const [communitiesStatus, setCommunitiesStatus] = useState<LoadStatus>('loading');
  const [communitiesError, setCommunitiesError] = useState<unknown>(null);

  const [selectedCommunityId, setSelectedCommunityIdState] = useState<string | null>(null);
  const selectedCommunityIdRef = useRef<string | null>(null);
  const autoSelectFirstRef = useRef(true);

  const [channels, setChannels] = useState<Channel[]>([]);
  const channelsRef = useRef<Channel[]>([]);
  channelsRef.current = channels;
  const [channelsStatus, setChannelsStatus] = useState<LoadStatus>('idle');
  const [channelsError, setChannelsError] = useState<unknown>(null);

  const [selectedChannelId, setSelectedChannelIdState] = useState<string | null>(null);
  const selectedChannelIdRef = useRef<string | null>(null);
  /** Channel to open once a newly selected community's channels load (voice bar navigation). */
  const pendingChannelRef = useRef<string | null>(null);

  const [notice, setNotice] = useState<WorkspaceNotice | null>(null);
  const noticeIdRef = useRef(1);

  // Phase 3/4: read markers, latest known message ids (unread), member sync.
  const [readState, setReadState] = useState<Record<string, ChannelRead>>({});
  const readStateRef = useRef<Record<string, ChannelRead>>({});
  const [latestByChannel, setLatestByChannel] = useState<Record<string, string>>({});
  const latestByChannelRef = useRef<Record<string, string>>({});
  const [memberSyncToken, setMemberSyncToken] = useState(0);
  const markReadTimersRef = useRef(new Map<string, number>());
  const markReadPendingRef = useRef(new Map<string, string>());
  const markReadInFlightRef = useRef(new Set<string>());
  const mountedRef = useRef(true);

  const { toasts, pushToast, dismissToast } = useToasts();
  const { subscribe } = useRealtime();

  const listReqId = useRef(0);
  const listAbort = useRef<AbortController | null>(null);
  const channelsReqId = useRef(0);
  const channelsAbort = useRef<AbortController | null>(null);

  const showNotice = useCallback((tone: WorkspaceNotice['tone'], message: string): void => {
    noticeIdRef.current += 1;
    setNotice({ id: noticeIdRef.current, tone, message });
  }, []);

  const dismissNotice = useCallback((): void => setNotice(null), []);

  const writeCommunities = useCallback((list: Community[]): void => {
    communitiesRef.current = list;
    setCommunities(list);
  }, []);

  const writeReadState = useCallback((next: Record<string, ChannelRead>): void => {
    readStateRef.current = next;
    setReadState(next);
  }, []);

  const writeLatest = useCallback((next: Record<string, string>): void => {
    latestByChannelRef.current = next;
    setLatestByChannel(next);
  }, []);

  const bumpMemberSync = useCallback((): void => {
    setMemberSyncToken((token) => token + 1);
  }, []);

  const updateLatestIfNewer = useCallback(
    (channelId: string, messageId: string): void => {
      const current = latestByChannelRef.current;
      const previous = current[channelId];
      if (previous && previous >= messageId) return;
      writeLatest({ ...current, [channelId]: messageId });
    },
    [writeLatest],
  );

  /** Cheapest possible unread seed: newest message id (`limit=1`) per text channel. */
  const seedLatestForChannels = useCallback(
    async (list: Channel[]): Promise<void> => {
      const textChannels = list.filter((channel) => channel.kind === 'text');
      await Promise.all(
        textChannels.map(async (channel) => {
          try {
            const page = await apiListMessages(channel.id, { limit: 1 });
            if (!mountedRef.current) return;
            const latest = page.messages[0]?.id;
            if (latest) updateLatestIfNewer(channel.id, latest);
          } catch (error) {
            if (isSessionExpiredError(error)) return;
            /* unread seeding is best-effort */
          }
        }),
      );
    },
    [updateLatestIfNewer],
  );

  const flushMarkReadRef = useRef<(channelId: string) => Promise<void>>(async () => undefined);

  const flushMarkRead = useCallback(
    async (channelId: string): Promise<void> => {
      if (markReadInFlightRef.current.has(channelId)) return;
      const pendingId = markReadPendingRef.current.get(channelId);
      if (!pendingId) return;
      const existing = readStateRef.current[channelId]?.last_read_message_id;
      if (existing && existing >= pendingId) {
        markReadPendingRef.current.delete(channelId);
        return;
      }
      markReadPendingRef.current.delete(channelId);
      markReadInFlightRef.current.add(channelId);
      try {
        const read = await apiMarkChannelRead(channelId, pendingId);
        if (!mountedRef.current) return;
        writeReadState({ ...readStateRef.current, [channelId]: read });
      } catch (error) {
        if (isSessionExpiredError(error)) return;
        /* transient/404: ignore; the next viewed message retries */
      } finally {
        markReadInFlightRef.current.delete(channelId);
        if (markReadPendingRef.current.has(channelId)) {
          window.setTimeout(() => {
            void flushMarkReadRef.current(channelId);
          }, 0);
        }
      }
    },
    [writeReadState],
  );

  const markChannelReadDebounced = useCallback((channelId: string, messageId: string): void => {
    if (!channelId || !messageId) return;
    const existing = readStateRef.current[channelId]?.last_read_message_id;
    const pending = markReadPendingRef.current.get(channelId);
    const bestPending = pending && pending > messageId ? pending : messageId;
    if (existing && existing >= bestPending) return;
    markReadPendingRef.current.set(channelId, bestPending);
    const existingTimer = markReadTimersRef.current.get(channelId);
    if (existingTimer !== undefined) window.clearTimeout(existingTimer);
    const timer = window.setTimeout(() => {
      markReadTimersRef.current.delete(channelId);
      void flushMarkReadRef.current(channelId);
    }, 450);
    markReadTimersRef.current.set(channelId, timer);
  }, []);

  flushMarkReadRef.current = flushMarkRead;

  const setSelectedCommunity = useCallback(
    (communityId: string | null, autoSelectFirstText = true): void => {
      selectedCommunityIdRef.current = communityId;
      autoSelectFirstRef.current = autoSelectFirstText;
      setSelectedCommunityIdState(communityId);
      if (communityId) memoryLastSelection = { userId, communityId };
    },
    [userId],
  );

  const handleCommunityGone = useCallback(
    (communityId: string): void => {
      const current = communitiesRef.current;
      const nextList = current.filter((community) => community.id !== communityId);
      writeCommunities(nextList);
      if (selectedCommunityIdRef.current === communityId) {
        setSelectedCommunity(nextList[0]?.id ?? null);
      }
      showNotice('warning', 'This community is no longer available.');
    },
    [setSelectedCommunity, showNotice, writeCommunities],
  );

  const fetchChannels = useCallback(
    async (communityId: string, options: ChannelsFetchOptions = {}): Promise<void> => {
      const reqId = ++channelsReqId.current;
      channelsAbort.current?.abort();
      const controller = new AbortController();
      channelsAbort.current = controller;

      if (options.clear) {
        channelsRef.current = [];
        setChannels([]);
        setChannelsError(null);
        selectedChannelIdRef.current = null;
        setSelectedChannelIdState(null);
      }
      if (!options.silent) {
        setChannelsStatus('loading');
        setChannelsError(null);
      }

      try {
        const list = await listChannels(communityId, controller.signal);
        if (reqId !== channelsReqId.current) return;
        if (selectedCommunityIdRef.current !== communityId) return;
        channelsRef.current = list;
        setChannels(list);
        setChannelsStatus('ready');
        setChannelsError(null);

        const prev = selectedChannelIdRef.current;
        const wanted = options.selectAfter;
        const openFirstText = options.autoSelectFirstText !== false;
        let next: string | null;
        if (wanted === null) {
          next = null;
        } else if (typeof wanted === 'string') {
          next = list.some((channel) => channel.id === wanted)
            ? wanted
            : prev && list.some((channel) => channel.id === prev)
              ? prev
              : openFirstText
                ? (list.find((channel) => channel.kind === 'text')?.id ?? null)
                : null;
        } else {
          next =
            prev && list.some((channel) => channel.id === prev)
              ? prev
              : openFirstText
                ? (list.find((channel) => channel.kind === 'text')?.id ?? null)
                : null;
        }
        selectedChannelIdRef.current = next;
        setSelectedChannelIdState(next);
        void seedLatestForChannels(list);
      } catch (error) {
        if (reqId !== channelsReqId.current) return;
        if (isAbortError(error) || isSessionExpiredError(error)) return;
        if (error instanceof ApiError && error.status === 404) {
          if (selectedCommunityIdRef.current === communityId) handleCommunityGone(communityId);
          return;
        }
        if (options.silent) {
          pushToast('error', "Couldn't refresh the channels. Try again.");
          return;
        }
        setChannelsStatus('error');
        setChannelsError(error);
      }
    },
    [handleCommunityGone, pushToast, seedLatestForChannels],
  );

  const applyCommunitiesList = useCallback(
    (list: Community[], allowMissingNotice: boolean): void => {
      const prevSelected = selectedCommunityIdRef.current;
      let nextSelected: string | null = prevSelected;

      if (!nextSelected || !list.some((community) => community.id === nextSelected)) {
        const remembered =
          memoryLastSelection && memoryLastSelection.userId === userId ? memoryLastSelection.communityId : null;
        nextSelected =
          remembered && list.some((community) => community.id === remembered)
            ? remembered
            : autoSelectFirstCommunityRef.current
              ? (list[0]?.id ?? null)
              : null;
        if (allowMissingNotice && prevSelected && !list.some((community) => community.id === prevSelected)) {
          showNotice('warning', 'This community is no longer available.');
        }
      }

      writeCommunities(list);
      selectedCommunityIdRef.current = nextSelected;
      autoSelectFirstRef.current = true;
      setSelectedCommunityIdState(nextSelected);
      if (nextSelected) {
        memoryLastSelection = { userId, communityId: nextSelected };
      } else if (memoryLastSelection?.userId === userId) {
        memoryLastSelection = null;
      }
      setCommunitiesStatus('ready');
      setCommunitiesError(null);
    },
    [showNotice, userId, writeCommunities],
  );

  // Apply the authoritative realtime `ready` snapshot (initial connect and every
  // reconnect): replace communities/read state, keep selections when still
  // valid, fall back sensibly, refresh channels for the selected community and
  // refresh members lists. Desktop may auto-select the first community/text
  // channel; compact stays on the list screen unless it already had a valid
  // selection.
  const applyReadySnapshot = useCallback(
    (snapshot: ReadySnapshot): void => {
      listReqId.current += 1;
      listAbort.current?.abort();
      channelsReqId.current += 1;
      channelsAbort.current?.abort();

      const readMap: Record<string, ChannelRead> = {};
      for (const read of snapshot.readState) readMap[read.channel_id] = read;
      writeReadState(readMap);

      const list = snapshot.communities.map((entry) => entry.community);
      const prevSelected = selectedCommunityIdRef.current;
      const prevValid = !!prevSelected && list.some((community) => community.id === prevSelected);
      let nextSelected: string | null;
      if (prevValid) {
        nextSelected = prevSelected;
      } else if (autoSelectFirstCommunityRef.current) {
        const remembered =
          memoryLastSelection && memoryLastSelection.userId === userId ? memoryLastSelection.communityId : null;
        nextSelected = prevSelected
          ? (list[0]?.id ?? null)
          : remembered && list.some((community) => community.id === remembered)
            ? remembered
            : (list[0]?.id ?? null);
      } else {
        nextSelected = null;
      }

      writeCommunities(list);
      selectedCommunityIdRef.current = nextSelected;
      setSelectedCommunityIdState(nextSelected);
      if (nextSelected) {
        memoryLastSelection = { userId, communityId: nextSelected };
      } else if (memoryLastSelection?.userId === userId) {
        memoryLastSelection = null;
      }
      setCommunitiesStatus('ready');
      setCommunitiesError(null);

      if (!nextSelected) {
        channelsRef.current = [];
        setChannels([]);
        setChannelsStatus('idle');
        setChannelsError(null);
        selectedChannelIdRef.current = null;
        setSelectedChannelIdState(null);
        bumpMemberSync();
        return;
      }

      const entry = snapshot.communities.find((item) => item.community.id === nextSelected);
      const readyChannels = entry ? sortChannels(entry.channels) : [];
      channelsRef.current = readyChannels;
      setChannels(readyChannels);
      setChannelsStatus('ready');
      setChannelsError(null);

      const prevChannel = selectedChannelIdRef.current;
      const pendingChannel = pendingChannelRef.current;
      pendingChannelRef.current = null;
      let nextChannel: string | null;
      if (pendingChannel && readyChannels.some((channel) => channel.id === pendingChannel)) {
        nextChannel = pendingChannel;
      } else if (prevChannel && readyChannels.some((channel) => channel.id === prevChannel)) {
        nextChannel = prevChannel;
      } else if (prevChannel) {
        nextChannel = readyChannels.find((channel) => channel.kind === 'text')?.id ?? null;
      } else if (autoSelectFirstRef.current && autoSelectFirstCommunityRef.current) {
        nextChannel = readyChannels.find((channel) => channel.kind === 'text')?.id ?? null;
      } else {
        nextChannel = null;
      }
      selectedChannelIdRef.current = nextChannel;
      setSelectedChannelIdState(nextChannel);
      void seedLatestForChannels(readyChannels);
      bumpMemberSync();
    },
    [bumpMemberSync, seedLatestForChannels, userId, writeCommunities, writeReadState],
  );

  const loadCommunities = useCallback(
    async (mode: 'initial' | 'refresh'): Promise<void> => {
      const reqId = ++listReqId.current;
      listAbort.current?.abort();
      const controller = new AbortController();
      listAbort.current = controller;

      if (mode === 'initial') {
        setCommunitiesStatus('loading');
        setCommunitiesError(null);
      }

      try {
        const list = await listCommunities(controller.signal);
        if (reqId !== listReqId.current) return;
        applyCommunitiesList(list, mode === 'refresh');
      } catch (error) {
        if (reqId !== listReqId.current) return;
        if (isAbortError(error) || isSessionExpiredError(error)) return;
        if (mode === 'refresh') {
          pushToast('error', describeActionError(error, "Couldn't refresh your communities. Try again."));
          return;
        }
        setCommunitiesError(error);
        setCommunitiesStatus('error');
      }
    },
    [applyCommunitiesList, pushToast],
  );

  // Initial load (StrictMode-safe: the in-flight request is aborted by the
  // generation guard on the second mount).
  useEffect(() => {
    void loadCommunities('initial');
  }, [loadCommunities]);

  // Load channels whenever the selected community changes.
  useEffect(() => {
    if (!selectedCommunityId) {
      channelsReqId.current += 1;
      channelsAbort.current?.abort();
      channelsAbort.current = null;
      channelsRef.current = [];
      setChannels([]);
      setChannelsStatus('idle');
      setChannelsError(null);
      selectedChannelIdRef.current = null;
      setSelectedChannelIdState(null);
      return;
    }
    memoryLastSelection = { userId, communityId: selectedCommunityId };
    const pendingChannel = pendingChannelRef.current;
    pendingChannelRef.current = null;
    void fetchChannels(selectedCommunityId, {
      clear: true,
      autoSelectFirstText: autoSelectFirstRef.current,
      selectAfter: pendingChannel ?? undefined,
    });
  }, [selectedCommunityId, userId, fetchChannels]);

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      listAbort.current?.abort();
      channelsAbort.current?.abort();
      for (const timer of markReadTimersRef.current.values()) window.clearTimeout(timer);
      markReadTimersRef.current.clear();
      markReadPendingRef.current.clear();
      markReadInFlightRef.current.clear();
      // "Last selected" lives in memory only and is dropped when the signed-in
      // workspace unmounts (sign out / session end).
      if (memoryLastSelection?.userId === userId) memoryLastSelection = null;
    };
  }, [userId]);

  const selectCommunity = useCallback(
    (communityId: string | null, options?: { autoSelectFirstText?: boolean }): void => {
      if (communityId === selectedCommunityIdRef.current) return;
      selectedCommunityIdRef.current = communityId;
      autoSelectFirstRef.current = options?.autoSelectFirstText ?? true;
      setSelectedCommunityIdState(communityId);
      if (communityId) memoryLastSelection = { userId, communityId };
    },
    [userId],
  );

  const selectChannel = useCallback((channelId: string | null): void => {
    selectedChannelIdRef.current = channelId;
    setSelectedChannelIdState(channelId);
  }, []);

  /**
   * Navigate to a channel that may belong to another community (voice bar
   * navigation): selects the community, then opens the requested channel once
   * its channels are loaded. Same-community channels open immediately.
   */
  const openChannelInCommunity = useCallback(
    (communityId: string, channelId: string): void => {
      if (selectedCommunityIdRef.current === communityId) {
        if (channelsRef.current.some((channel) => channel.id === channelId)) {
          selectedChannelIdRef.current = channelId;
          setSelectedChannelIdState(channelId);
          return;
        }
        pendingChannelRef.current = null;
        void fetchChannels(communityId, { selectAfter: channelId, silent: true });
        return;
      }
      pendingChannelRef.current = channelId;
      selectCommunity(communityId);
    },
    [fetchChannels, selectCommunity],
  );

  const retryCommunities = useCallback((): void => {
    void loadCommunities('initial');
  }, [loadCommunities]);

  const refreshCommunities = useCallback(async (): Promise<void> => {
    await loadCommunities('refresh');
  }, [loadCommunities]);

  const retryChannels = useCallback((): void => {
    const communityId = selectedCommunityIdRef.current;
    if (!communityId) return;
    void fetchChannels(communityId, { autoSelectFirstText: autoSelectFirstRef.current });
  }, [fetchChannels]);

  const replaceCommunity = useCallback(
    (updated: Community): void => {
      const current = communitiesRef.current;
      const exists = current.some((community) => community.id === updated.id);
      writeCommunities(
        exists ? current.map((community) => (community.id === updated.id ? updated : community)) : [...current, updated],
      );
    },
    [writeCommunities],
  );

  const createCommunityAndSelect = useCallback(
    async (input: CreateCommunityInput): Promise<Community> => {
      const created = await apiCreateCommunity(input);
      replaceCommunity(created);
      setSelectedCommunity(created.id);
      return created;
    },
    [replaceCommunity, setSelectedCommunity],
  );

  const joinCommunityAndSelect = useCallback(
    async (inviteCode: string): Promise<Community> => {
      const joined = await apiJoinCommunity(inviteCode);
      replaceCommunity(joined);
      setSelectedCommunity(joined.id);
      return joined;
    },
    [replaceCommunity, setSelectedCommunity],
  );

  const updateCommunityDetails = useCallback(
    async (patch: UpdateCommunityPatch): Promise<Community> => {
      const communityId = selectedCommunityIdRef.current;
      if (!communityId) throw new Error('No community selected');
      const updated = await apiUpdateCommunity(communityId, patch);
      replaceCommunity(updated);
      return updated;
    },
    [replaceCommunity],
  );

  const dropCommunityLocally = useCallback(
    (communityId: string): void => {
      const current = communitiesRef.current;
      const index = current.findIndex((community) => community.id === communityId);
      const remaining = current.filter((community) => community.id !== communityId);
      writeCommunities(remaining);
      if (selectedCommunityIdRef.current === communityId) {
        const fallback = remaining[index]?.id ?? remaining[index - 1]?.id ?? remaining[0]?.id ?? null;
        setSelectedCommunity(fallback);
        if (!fallback && memoryLastSelection?.userId === userId) memoryLastSelection = null;
      }
    },
    [setSelectedCommunity, userId, writeCommunities],
  );

  const deleteCommunityAndSelect = useCallback(
    async (communityId: string): Promise<{ name: string }> => {
      const name = communitiesRef.current.find((community) => community.id === communityId)?.name ?? 'Community';
      await apiDeleteCommunity(communityId);
      dropCommunityLocally(communityId);
      pushToast('success', `Deleted ${name}.`);
      return { name };
    },
    [dropCommunityLocally, pushToast],
  );

  const leaveCommunity = useCallback(
    async (communityId: string): Promise<{ name: string }> => {
      const name = communitiesRef.current.find((community) => community.id === communityId)?.name ?? 'Community';
      await apiRemoveMember(communityId, userId);
      dropCommunityLocally(communityId);
      pushToast('success', `You left ${name}.`);
      return { name };
    },
    [dropCommunityLocally, pushToast, userId],
  );

  const createChannelInSelected = useCallback(
    async (input: CreateChannelInput): Promise<Channel> => {
      const communityId = selectedCommunityIdRef.current;
      if (!communityId) throw new Error('No community selected');
      const created = await apiCreateChannel(communityId, input);
      await fetchChannels(communityId, { selectAfter: created.id, silent: true });
      return created;
    },
    [fetchChannels],
  );

  const updateChannelAndRefresh = useCallback(
    async (channelId: string, patch: UpdateChannelPatch): Promise<Channel> => {
      const updated = await apiUpdateChannel(channelId, patch);
      const communityId = selectedCommunityIdRef.current;
      if (communityId) {
        await fetchChannels(communityId, { selectAfter: selectedChannelIdRef.current, silent: true });
      }
      return updated;
    },
    [fetchChannels],
  );

  const deleteChannelAndRefresh = useCallback(
    async (channelId: string): Promise<void> => {
      const communityId = selectedCommunityIdRef.current;
      const current = channelsRef.current;
      const index = current.findIndex((channel) => channel.id === channelId);
      const remaining = current.filter((channel) => channel.id !== channelId);
      const nextId = remaining[index]?.id ?? remaining[index - 1]?.id ?? remaining[0]?.id ?? null;
      await apiDeleteChannel(channelId);
      pushToast('info', 'This channel was deleted.');
      if (communityId) {
        await fetchChannels(communityId, { selectAfter: nextId, silent: true });
      }
    },
    [fetchChannels, pushToast],
  );

  const dropCommunityWithNotice = useCallback(
    (communityId: string, message: string): void => {
      const exists = communitiesRef.current.some((community) => community.id === communityId);
      if (!exists) return;
      dropCommunityLocally(communityId);
      showNotice('warning', message);
    },
    [dropCommunityLocally, showNotice],
  );

  // ---- realtime event wiring (Phase 3/4) ----
  function handleRealtimeEvent(event: RealtimeClientEvent): void {
    switch (event.type) {
      case 'ready':
        applyReadySnapshot(event.snapshot);
        break;
      case 'channel.created':
      case 'channel.updated': {
        const channel = event.channel;
        if (channel.community_id !== selectedCommunityIdRef.current) return;
        const current = channelsRef.current;
        const exists = current.some((item) => item.id === channel.id);
        const next = sortChannels(
          exists ? current.map((item) => (item.id === channel.id ? channel : item)) : [...current, channel],
        );
        channelsRef.current = next;
        setChannels(next);
        if (!exists) {
          setChannelsStatus('ready');
          setChannelsError(null);
        }
        break;
      }
      case 'channel.deleted': {
        if (event.communityId !== selectedCommunityIdRef.current) return;
        const current = channelsRef.current;
        const index = current.findIndex((item) => item.id === event.id);
        if (index < 0) return;
        const remaining = current.filter((item) => item.id !== event.id);
        channelsRef.current = remaining;
        setChannels(remaining);
        if (selectedChannelIdRef.current === event.id) {
          const nextId = remaining[index]?.id ?? remaining[index - 1]?.id ?? remaining[0]?.id ?? null;
          selectedChannelIdRef.current = nextId;
          setSelectedChannelIdState(nextId);
        }
        break;
      }
      case 'community.updated': {
        const communityId = event.communityId;
        if (!communitiesRef.current.some((community) => community.id === communityId)) return;
        void apiGetCommunity(communityId).then(
          (updated) => replaceCommunity(updated),
          (error: unknown) => {
            if (error instanceof ApiError && error.status === 404) handleCommunityGone(communityId);
          },
        );
        break;
      }
      case 'community.deleted': {
        const communityId = event.communityId;
        const exists = communitiesRef.current.some((community) => community.id === communityId);
        if (!exists) return;
        dropCommunityLocally(communityId);
        pushToast('info', 'This community no longer exists.');
        break;
      }
      case 'community.member.joined': {
        if (communitiesRef.current.some((community) => community.id === event.communityId)) {
          bumpMemberSync();
        } else if (event.userId === userId) {
          void refreshCommunities();
        }
        break;
      }
      case 'community.member.updated': {
        const known = communitiesRef.current.some((community) => community.id === event.communityId);
        if (known) bumpMemberSync();
        if (event.userId === userId) {
          if (known) {
            void apiGetCommunity(event.communityId).then(
              (updated) => replaceCommunity(updated),
              (error: unknown) => {
                if (error instanceof ApiError && error.status === 404) handleCommunityGone(event.communityId);
              },
            );
          } else {
            void refreshCommunities();
          }
        }
        break;
      }
      case 'community.member.removed': {
        const known = communitiesRef.current.some((community) => community.id === event.communityId);
        if (known) bumpMemberSync();
        if (event.userId === userId && known) {
          const name =
            communitiesRef.current.find((community) => community.id === event.communityId)?.name ?? 'the community';
          dropCommunityWithNotice(event.communityId, `You were removed from ${name}.`);
        }
        break;
      }
      case 'message.created': {
        const message = event.message;
        if (channelsRef.current.some((channel) => channel.id === message.channel_id)) {
          updateLatestIfNewer(message.channel_id, message.id);
        }
        break;
      }
      default:
        break;
    }
  }

  const realtimeHandlerRef = useRef<(event: RealtimeClientEvent) => void>(() => undefined);
  realtimeHandlerRef.current = handleRealtimeEvent;

  useEffect(() => {
    return subscribe((event) => realtimeHandlerRef.current(event));
  }, [subscribe]);

  const isChannelUnread = useCallback(
    (channelId: string): boolean => {
      const latest = latestByChannel[channelId];
      if (!latest) return false;
      const lastRead = readState[channelId]?.last_read_message_id;
      return !lastRead || latest > lastRead;
    },
    [latestByChannel, readState],
  );

  const selectedCommunity = communities.find((community) => community.id === selectedCommunityId) ?? null;
  const selectedChannel = channels.find((channel) => channel.id === selectedChannelId) ?? null;

  return {
    communities,
    communitiesStatus,
    communitiesError,
    selectedCommunityId,
    selectedCommunity,
    channels,
    channelsStatus,
    channelsError,
    selectedChannelId,
    selectedChannel,
    notice,
    toasts,
    pushToast,
    dismissToast,
    showNotice,
    dismissNotice,
    isChannelUnread,
    markChannelReadDebounced,
    memberSyncToken,
    storeCommunity: replaceCommunity,
    selectCommunity,
    selectChannel,
    openChannelInCommunity,
    retryCommunities,
    refreshCommunities,
    retryChannels,
    createCommunityAndSelect,
    joinCommunityAndSelect,
    updateCommunityDetails,
    deleteCommunityAndSelect,
    leaveCommunity,
    createChannelInSelected,
    updateChannelAndRefresh,
    deleteChannelAndRefresh,
  };
}

export type WorkspaceController = ReturnType<typeof useWorkspace>;
