// AddFriendSearch — debounced user search + Add friend actions inside the
// Friends tab. Debounce ~300 ms, Enter searches immediately, clear button
// resets. Results are flat ledger rows with presence (Online/Offline/Unknown),
// relationship-aware actions (Add friend / Request sent / Friends / reverse
// pending hint), per-row inline errors and a shared Retry-After countdown for
// 429s.

import { useCallback, useEffect, useRef, useState, type FormEvent } from 'react';
import { ApiError } from '../../lib/api';
import type { PublicUser } from '../../lib/auth-api';
import type { FriendRequest, FriendRequests } from '../../lib/friends-api';
import { searchUsers } from '../../lib/friends-api';
import { Alert } from '../../components/Alert';
import { Avatar } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { ErrorState } from '../../components/ErrorState';
import { Icon } from '../../components/Icon';
import { IconButton } from '../../components/IconButton';
import { PresenceIndicator, type PresenceStatus } from '../../components/PresenceIndicator';
import { TextField } from '../../components/TextField';
import {
  describeAddFriendError,
  describeFriendsLoadFailure,
  isAbortError,
  isSessionExpiredError,
  rateLimitMessage,
} from '../auth/error-copy';
import { useRealtime } from '../realtime/RealtimeProvider';

const SEARCH_DEBOUNCE_MS = 300;
const SEARCH_MAX_CHARS = 64;

export interface AddFriendSearchProps {
  friends: PublicUser[];
  requests: FriendRequests;
  onSendRequest: (userId: string) => Promise<FriendRequest>;
  onRefresh: () => Promise<void>;
  onNavigateRequests: () => void;
}

type SearchStatus = 'idle' | 'searching' | 'ready' | 'error';

export function AddFriendSearch({
  friends,
  requests,
  onSendRequest,
  onRefresh,
  onNavigateRequests,
}: AddFriendSearchProps) {
  const { status: realtimeStatus, browserOnline, onlineUserIds } = useRealtime();
  const [query, setQuery] = useState('');
  const [status, setStatus] = useState<SearchStatus>('idle');
  const [results, setResults] = useState<PublicUser[]>([]);
  const [error, setError] = useState<unknown>(null);
  const [rowBusy, setRowBusy] = useState<string | null>(null);
  const [rowErrors, setRowErrors] = useState<Record<string, string>>({});
  const [sentIds, setSentIds] = useState<Set<string>>(() => new Set());
  const [announcement, setAnnouncement] = useState('');
  const [cooldownUntil, setCooldownUntil] = useState<number | null>(null);
  const [clockNow, setClockNow] = useState<number>(() => Date.now());

  const inputRef = useRef<HTMLInputElement | null>(null);
  const searchSeqRef = useRef(0);
  const abortRef = useRef<AbortController | null>(null);
  const debounceRef = useRef<number | null>(null);

  const cooldownActive = cooldownUntil !== null;
  const cooldownRemaining = cooldownUntil === null ? 0 : Math.max(0, Math.ceil((cooldownUntil - clockNow) / 1000));

  useEffect(() => {
    if (cooldownUntil === null) return;
    const tick = (): void => setClockNow(Date.now());
    tick();
    const timer = window.setInterval(tick, 1000);
    return () => window.clearInterval(timer);
  }, [cooldownUntil]);

  useEffect(() => {
    if (cooldownUntil === null || cooldownRemaining > 0) return;
    setCooldownUntil(null);
  }, [cooldownUntil, cooldownRemaining]);

  const runSearch = useCallback((raw: string): void => {
    const term = raw.trim();
    const seq = ++searchSeqRef.current;
    abortRef.current?.abort();
    abortRef.current = null;
    if (term.length === 0) {
      setStatus('idle');
      setResults([]);
      setError(null);
      return;
    }
    const controller = new AbortController();
    abortRef.current = controller;
    setStatus('searching');
    setError(null);
    searchUsers(term, controller.signal).then(
      (users) => {
        if (seq !== searchSeqRef.current) return;
        setResults(users);
        setStatus('ready');
      },
      (err: unknown) => {
        if (seq !== searchSeqRef.current || isAbortError(err) || isSessionExpiredError(err)) return;
        setError(err);
        setStatus('error');
      },
    );
  }, []);

  // Debounced search as the user types; blank input returns to the prompt.
  useEffect(() => {
    const term = query.trim();
    if (debounceRef.current !== null) {
      window.clearTimeout(debounceRef.current);
      debounceRef.current = null;
    }
    if (term.length === 0) {
      searchSeqRef.current += 1;
      abortRef.current?.abort();
      abortRef.current = null;
      setStatus('idle');
      setResults([]);
      setError(null);
      return;
    }
    // Any in-flight search for the previous query is now stale.
    searchSeqRef.current += 1;
    abortRef.current?.abort();
    abortRef.current = null;
    debounceRef.current = window.setTimeout(() => {
      debounceRef.current = null;
      runSearch(query);
    }, SEARCH_DEBOUNCE_MS);
    return () => {
      if (debounceRef.current !== null) {
        window.clearTimeout(debounceRef.current);
        debounceRef.current = null;
      }
    };
  }, [query, runSearch]);

  // Drop optimistic "sent" markers once the server requests list no longer
  // contains them (accepted, declined, removed friend, or blocked).
  useEffect(() => {
    setSentIds((current) => {
      if (current.size === 0) return current;
      const outgoingIds = new Set(requests.outgoing.map((request) => request.to.id));
      const next = new Set<string>();
      for (const id of current) {
        if (outgoingIds.has(id)) next.add(id);
      }
      return next.size === current.size ? current : next;
    });
  }, [requests.outgoing]);

  useEffect(() => {
    return () => {
      abortRef.current?.abort();
      if (debounceRef.current !== null) window.clearTimeout(debounceRef.current);
    };
  }, []);

  function handleQueryChange(next: string): void {
    setQuery(next.slice(0, SEARCH_MAX_CHARS));
    setRowErrors({});
    setAnnouncement('');
  }

  function clearSearch(): void {
    if (debounceRef.current !== null) {
      window.clearTimeout(debounceRef.current);
      debounceRef.current = null;
    }
    searchSeqRef.current += 1;
    abortRef.current?.abort();
    abortRef.current = null;
    setQuery('');
    setStatus('idle');
    setResults([]);
    setError(null);
    setRowErrors({});
    setAnnouncement('');
    inputRef.current?.focus();
  }

  function handleSubmit(event: FormEvent<HTMLFormElement>): void {
    event.preventDefault();
    if (debounceRef.current !== null) {
      window.clearTimeout(debounceRef.current);
      debounceRef.current = null;
    }
    runSearch(query);
  }

  const presenceFor = (userId: string): PresenceStatus => {
    if (!browserOnline || realtimeStatus !== 'connected') return 'unknown';
    return onlineUserIds.has(userId) ? 'online' : 'offline';
  };

  async function handleAdd(user: PublicUser): Promise<void> {
    if (rowBusy !== null || cooldownActive) return;
    setRowBusy(user.id);
    setRowErrors((current) => {
      const next = { ...current };
      delete next[user.id];
      return next;
    });
    setAnnouncement('');
    try {
      await onSendRequest(user.id);
      setSentIds((current) => {
        const next = new Set(current);
        next.add(user.id);
        return next;
      });
      setAnnouncement(`Friend request sent to @${user.username}.`);
    } catch (err) {
      if (isSessionExpiredError(err)) return;
      const copy = describeAddFriendError(err, user.username);
      if (copy.cooldownSecs !== null && copy.cooldownSecs > 0) {
        setClockNow(Date.now());
        setCooldownUntil(Date.now() + copy.cooldownSecs * 1000);
      } else {
        setRowErrors((current) => ({ ...current, [user.id]: copy.message }));
      }
      if (err instanceof ApiError && (err.status === 409 || err.status === 403 || err.status === 404)) {
        void onRefresh();
      }
    } finally {
      setRowBusy(null);
    }
  }

  const trimmedQuery = query.trim();

  return (
    <section className="friends-search-block" aria-labelledby="friend-search-title">
      <div className="friends-section-head">
        <h2 id="friend-search-title" className="friends-section-title type-overline">
          Add a friend
        </h2>
        <div className="measure-rule" aria-hidden="true">
          <span className="measure-rule__segment" />
          <span className="measure-rule__line" />
        </div>
      </div>

      <form className="friend-search" role="search" onSubmit={handleSubmit} noValidate>
        <div className="friend-search__row">
          <TextField
            label="Username"
            name="friend_search"
            value={query}
            onChange={handleQueryChange}
            helperText="Enter a Vimto username to find people."
            placeholder="username"
            maxLength={SEARCH_MAX_CHARS}
            autoComplete="off"
            autoCapitalize="none"
            autoCorrect="off"
            spellCheck={false}
            inputRef={inputRef}
            className="friend-search__field"
          />
          <div className="friend-search__actions">
            {query.length > 0 ? (
              <IconButton label="Clear search" icon="x" variant="ghost" size="md" onClick={clearSearch} />
            ) : null}
            <Button
              type="submit"
              variant="secondary"
              size="md"
              iconLeft="search"
              disabled={trimmedQuery.length === 0}
            >
              Search
            </Button>
          </div>
        </div>
      </form>

      <span className="visually-hidden" role="status" aria-live="polite" aria-atomic="true">
        {announcement}
      </span>

      {cooldownActive && cooldownRemaining > 0 ? (
        <Alert tone="warning" icon="clock" role="alert" className="friend-search__cooldown">
          <p>{rateLimitMessage(cooldownRemaining)}</p>
        </Alert>
      ) : null}

      {status === 'idle' ? (
        <p className="friend-search__prompt">Start typing a username to find someone.</p>
      ) : null}

      {status === 'searching' ? (
        <div className="friend-search__skeleton" role="status" aria-live="polite">
          <span className="visually-hidden">Searching…</span>
          {[0, 1, 2].map((row) => (
            <div key={row} className="friend-skeleton-row" aria-hidden="true">
              <span className="skeleton friend-skeleton-row__avatar" />
              <div className="friend-skeleton-row__lines">
                <span className="skeleton" style={{ width: `${48 - row * 6}%`, height: 12 }} />
                <span className="skeleton" style={{ width: '30%', height: 10 }} />
              </div>
              <span className="skeleton friend-skeleton-row__action" />
            </div>
          ))}
        </div>
      ) : null}

      {status === 'error' ? (
        <div className="friend-search__state">
          <ErrorState
            {...describeFriendsLoadFailure(error, 'search')}
            onRetry={() => runSearch(query)}
            headingLevel={3}
            className="error-slip--compact"
          />
        </div>
      ) : null}

      {status === 'ready' && results.length === 0 ? (
        <div className="friend-search__empty">
          <p className="friend-search__empty-title">No users found</p>
          <p className="friend-search__empty-body">Try a different username.</p>
        </div>
      ) : null}

      {status === 'ready' && results.length > 0 ? (
        <ul className="friend-results" aria-label="Search results">
          {results.map((user) => {
            const isFriend = friends.some((friend) => friend.id === user.id);
            const outgoing = requests.outgoing.some((request) => request.to.id === user.id);
            const incoming = requests.incoming.some((request) => request.from.id === user.id);
            const sent = sentIds.has(user.id);
            const rowError = rowErrors[user.id];
            return (
              <li key={user.id} className="friend-result">
                <div className="friend-result__main">
                  <Avatar name={user.display_name} url={user.avatar_url} size="md" />
                  <div className="friend-result__identity">
                    <span className="friend-result__name">{user.display_name}</span>
                    <span className="friend-result__username">@{user.username}</span>
                  </div>
                  <PresenceIndicator status={presenceFor(user.id)} className="friend-result__presence" />
                  <div className="friend-result__action">
                    {isFriend ? (
                      <Button type="button" variant="secondary" size="md" iconLeft="user-check" disabled>
                        Friends
                      </Button>
                    ) : sent || outgoing ? (
                      <Button type="button" variant="secondary" size="md" iconLeft="clock" disabled>
                        Request sent
                      </Button>
                    ) : incoming ? (
                      <p className="friend-result__hint">
                        They already sent you a request — see{' '}
                        <button type="button" className="link-button" onClick={onNavigateRequests}>
                          Requests
                        </button>
                        .
                      </p>
                    ) : (
                      <Button
                        type="button"
                        variant="primary"
                        size="md"
                        iconLeft="user-plus"
                        loading={rowBusy === user.id}
                        loadingLabel="Sending…"
                        disabled={rowBusy !== null || cooldownActive}
                        onClick={() => void handleAdd(user)}
                      >
                        Add friend
                      </Button>
                    )}
                  </div>
                </div>
                {rowError ? (
                  <p className="friend-result__error" role="alert">
                    <Icon name="circle-alert" size={16} />
                    <span>{rowError}</span>
                  </p>
                ) : null}
              </li>
            );
          })}
        </ul>
      ) : null}
    </section>
  );
}
