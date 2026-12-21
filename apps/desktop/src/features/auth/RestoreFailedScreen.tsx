// Restore-failed screen — Cordial Press stamped slip on the measure-grid canvas.
// A stored refresh token exists but could not be exchanged right now
// (offline/unreachable or server trouble). The token is NOT wiped here — the
// user can retry. "Sign in with another account" is the explicit escape hatch
// that clears the saved session on this device. Tonal warning/danger semantics
// and all copy/behavior are unchanged.

import { useEffect, useState } from 'react';
import { Brand } from '../../components/Brand';
import { Button } from '../../components/Button';
import { Icon } from '../../components/Icon';
import { isOffline } from './error-copy';
import { usesWebCookieSessions } from '../../lib/session-mode';

interface RestoreFailedScreenProps {
  kind: 'connectivity' | 'server';
  onRetry: () => void;
  onUseDifferentAccount: () => Promise<void>;
}

export function RestoreFailedScreen({ kind, onRetry, onUseDifferentAccount }: RestoreFailedScreenProps) {
  const [offline, setOffline] = useState<boolean>(() => isOffline());
  const [clearing, setClearing] = useState(false);

  useEffect(() => {
    const update = (): void => setOffline(isOffline());
    window.addEventListener('online', update);
    window.addEventListener('offline', update);
    return () => {
      window.removeEventListener('online', update);
      window.removeEventListener('offline', update);
    };
  }, []);

  const connectivity = kind === 'connectivity';
  const title = offline
    ? "You're offline"
    : connectivity
      ? "Can't reach Vimto right now"
      : 'Vimto is having trouble right now';
  const savedLocation = usesWebCookieSessions() ? 'in this browser' : 'on this device';
  const body = connectivity
    ? `Your saved session is still ${savedLocation}. Reconnect and try again.`
    : `Your saved session is still ${savedLocation}. Try again in a moment.`;
  const icon = offline || connectivity ? 'wifi-off' : 'triangle-alert';

  async function handleDifferentAccount(): Promise<void> {
    if (clearing) return;
    setClearing(true);
    try {
      await onUseDifferentAccount();
    } finally {
      setClearing(false);
    }
  }

  return (
    <main className="state-screen">
      <div className="state-screen__inner">
        <Brand size="lg" wordmarkAs="h1" />
        <section
          className="state-card"
          role="alert"
          aria-labelledby="restore-error-title"
          aria-describedby="restore-error-body"
        >
          <span className={`state-card__icon state-card__icon--${connectivity ? 'warning' : 'danger'}`} aria-hidden="true">
            <Icon name={icon} size={24} />
          </span>
          <h2 id="restore-error-title" className="state-card__title">
            {title}
          </h2>
          <p id="restore-error-body" className="state-card__body">
            {body}
          </p>
          <div className="state-card__actions">
            <Button variant="primary" size="md" iconLeft="rotate-cw" onClick={onRetry}>
              Try again
            </Button>
            <Button
              variant="ghost"
              size="md"
              loading={clearing}
              loadingLabel="Signing out…"
              onClick={() => void handleDifferentAccount()}
            >
              Sign in with another account
            </Button>
          </div>
        </section>
      </div>
    </main>
  );
}
