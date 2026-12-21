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
import { useToasts } from '../../components/Toast';
import { describeActionError, isAbortError, isSessionExpiredError } from '../auth/error-copy';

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

  const [notice, setNotice] = useState<WorkspaceNotice | null>(null);
  const noticeIdRef = useRef(1);

  const { toasts, pushToast, dismissToast } = useToasts();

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
    [handleCommunityGone, pushToast],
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
    void fetchChannels(selectedCommunityId, { clear: true, autoSelectFirstText: autoSelectFirstRef.current });
  }, [selectedCommunityId, userId, fetchChannels]);

  useEffect(() => {
    return () => {
      listAbort.current?.abort();
      channelsAbort.current?.abort();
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
    storeCommunity: replaceCommunity,
    selectCommunity,
    selectChannel,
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
