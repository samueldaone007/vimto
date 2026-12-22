// RealtimeProvider — ties the Phase 3 WebSocket client to the auth session.
// Mounted inside AuthProvider (see App.tsx). While authenticated it obtains
// tickets through authedRequest and exposes status, presence, subscriptions and
// the typing helper; on sign-out / session expiry the socket is closed and no
// reconnect is attempted. Tokens and tickets are never logged.

import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import { useAuth } from '../auth/AuthProvider';
import {
  RealtimeClient,
  type RealtimeClientEvent,
  type RealtimeStatus,
} from '../../lib/realtime';
import type { VoiceParticipant } from '../../lib/voice';

export interface RealtimeContextValue {
  status: RealtimeStatus;
  /** Consecutive failed attempts since the last successful `ready`. */
  attempt: number;
  browserOnline: boolean;
  /** Users currently online in shared communities (including the caller). */
  onlineUserIds: ReadonlySet<string>;
  /** Incremented on every `ready` snapshot (initial connect and reconnects). */
  readyGeneration: number;
  /**
   * Voice channel roster from server state (`ready.voice_states` +
   * `voice.state.updated`), keyed by channel id. Empty channels are omitted.
   */
  voiceStates: Readonly<Record<string, VoiceParticipant[]>>;
  subscribe: (listener: (event: RealtimeClientEvent) => void) => () => void;
  sendTyping: (channelId: string) => void;
  sendDmTyping: (conversationId: string) => void;
  reconnectNow: () => void;
}

const RealtimeContext = createContext<RealtimeContextValue | null>(null);

export function RealtimeProvider({ children }: { children: ReactNode }) {
  const { state } = useAuth();
  const userId = state.status === 'authenticated' ? state.user.id : null;

  const [status, setStatus] = useState<RealtimeStatus>('idle');
  const [attempt, setAttempt] = useState(0);
  const [browserOnline, setBrowserOnline] = useState<boolean>(() =>
    typeof navigator === 'undefined' ? true : navigator.onLine !== false,
  );
  const [onlineUserIds, setOnlineUserIds] = useState<ReadonlySet<string>>(() => new Set<string>());
  const [readyGeneration, setReadyGeneration] = useState(0);
  const [voiceStates, setVoiceStates] = useState<Readonly<Record<string, VoiceParticipant[]>>>({});

  const clientRef = useRef<RealtimeClient | null>(null);
  const listenersRef = useRef(new Set<(event: RealtimeClientEvent) => void>());

  // Browser connectivity signals: offline immediately marks the UI offline;
  // online + tab-visible trigger an immediate reconnect when waiting on backoff.
  useEffect(() => {
    if (typeof window === 'undefined') return;
    const handleOnline = (): void => {
      setBrowserOnline(true);
      clientRef.current?.reconnectNow();
    };
    const handleOffline = (): void => {
      setBrowserOnline(false);
    };
    const handleVisibility = (): void => {
      if (document.visibilityState === 'visible' && navigator.onLine !== false) {
        clientRef.current?.reconnectNow();
      }
    };
    window.addEventListener('online', handleOnline);
    window.addEventListener('offline', handleOffline);
    document.addEventListener('visibilitychange', handleVisibility);
    return () => {
      window.removeEventListener('online', handleOnline);
      window.removeEventListener('offline', handleOffline);
      document.removeEventListener('visibilitychange', handleVisibility);
    };
  }, []);

  useEffect(() => {
    if (state.status !== 'authenticated' || !userId) {
      setStatus('idle');
      setAttempt(0);
      setOnlineUserIds(new Set<string>());
      setReadyGeneration(0);
      setVoiceStates({});
      return;
    }
    setStatus('connecting');
    setAttempt(0);
    setOnlineUserIds(new Set<string>());
    setReadyGeneration(0);
    setVoiceStates({});

    const channelCommunity = new Map<string, string>();
    const pruneCommunity = (communityId: string): void => {
      const removedChannels = new Set<string>();
      for (const [channelId, owner] of channelCommunity) {
        if (owner === communityId) {
          channelCommunity.delete(channelId);
          removedChannels.add(channelId);
        }
      }
      if (removedChannels.size === 0) return;
      setVoiceStates((previous) => {
        let changed = false;
        const next = { ...previous };
        for (const channelId of removedChannels) {
          if (channelId in next) {
            delete next[channelId];
            changed = true;
          }
        }
        return changed ? next : previous;
      });
    };

    const client = new RealtimeClient({
      onState: (nextStatus, nextAttempt) => {
        setStatus(nextStatus);
        setAttempt(nextAttempt);
      },
      onEvent: (event) => {
        if (event.type === 'ready') {
          setOnlineUserIds(new Set(event.snapshot.onlineUserIds));
          channelCommunity.clear();
          const map: Record<string, VoiceParticipant[]> = {};
          for (const entry of event.snapshot.voiceStates) {
            if (entry.participants.length > 0) map[entry.channel_id] = entry.participants;
          }
          for (const entry of event.snapshot.communities) {
            for (const channel of entry.channels) channelCommunity.set(channel.id, entry.community.id);
          }
          setVoiceStates(map);
          setReadyGeneration((generation) => generation + 1);
        } else if (event.type === 'presence.updated') {
          setOnlineUserIds((previous) => {
            const next = new Set(previous);
            if (event.status === 'online') next.add(event.userId);
            else next.delete(event.userId);
            return next;
          });
        } else if (event.type === 'voice.state.updated') {
          setVoiceStates((previous) => {
            const next = { ...previous };
            if (event.participants.length === 0) delete next[event.channelId];
            else next[event.channelId] = event.participants;
            return next;
          });
        } else if (event.type === 'channel.created' || event.type === 'channel.updated') {
          channelCommunity.set(event.channel.id, event.channel.community_id);
        } else if (event.type === 'channel.deleted') {
          channelCommunity.delete(event.id);
          setVoiceStates((previous) => {
            if (!(event.id in previous)) return previous;
            const next = { ...previous };
            delete next[event.id];
            return next;
          });
        } else if (event.type === 'community.deleted') {
          pruneCommunity(event.communityId);
        } else if (event.type === 'community.member.removed' && event.userId === userId) {
          pruneCommunity(event.communityId);
        }
        for (const listener of Array.from(listenersRef.current)) {
          try {
            listener(event);
          } catch (error) {
            // A faulty subscriber must never break the socket loop.
            console.warn('[vimto] realtime subscriber failed', error);
          }
        }
      },
    });
    clientRef.current = client;
    // A small defer avoids a duplicate ticket request under React StrictMode's
    // development mount/unmount cycle (cleanup cancels before start).
    const startTimer = window.setTimeout(() => {
      if (clientRef.current === client) client.start();
    }, 60);

    return () => {
      window.clearTimeout(startTimer);
      if (clientRef.current === client) clientRef.current = null;
      client.stop();
    };
  }, [state.status, userId]);

  const subscribe = useCallback((listener: (event: RealtimeClientEvent) => void): (() => void) => {
    listenersRef.current.add(listener);
    return () => {
      listenersRef.current.delete(listener);
    };
  }, []);

  const sendTyping = useCallback((channelId: string): void => {
    clientRef.current?.sendTyping(channelId);
  }, []);

  const sendDmTyping = useCallback((conversationId: string): void => {
    clientRef.current?.sendDmTyping(conversationId);
  }, []);

  const reconnectNow = useCallback((): void => {
    clientRef.current?.reconnectNow();
  }, []);

  const value = useMemo<RealtimeContextValue>(
    () => ({
      status,
      attempt,
      browserOnline,
      onlineUserIds,
      readyGeneration,
      voiceStates,
      subscribe,
      sendTyping,
      sendDmTyping,
      reconnectNow,
    }),
    [status, attempt, browserOnline, onlineUserIds, readyGeneration, voiceStates, subscribe, sendTyping, sendDmTyping, reconnectNow],
  );

  return <RealtimeContext.Provider value={value}>{children}</RealtimeContext.Provider>;
}

export function useRealtime(): RealtimeContextValue {
  const context = useContext(RealtimeContext);
  if (!context) {
    throw new Error('useRealtime must be used inside <RealtimeProvider>.');
  }
  return context;
}
