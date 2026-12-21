// ConnectionBanner — persistent, non-blocking offline / reconnecting strip
// (COMPONENTS.md §2.28). Flat honey notice strip in document flow at the top of
// the channel content; no dismiss. Offline uses the normative copy and a Retry
// action; reconnecting appears after a short grace period to avoid flashing.

import { useEffect, useState } from 'react';
import { Button } from './Button';
import { Icon } from './Icon';
import { useRealtime } from '../features/realtime/RealtimeProvider';

const RECONNECTING_GRACE_MS = 900;

export function ConnectionBanner() {
  const { status, browserOnline, reconnectNow } = useRealtime();
  const reconnecting = browserOnline && status !== 'connected' && status !== 'idle';
  const [showReconnecting, setShowReconnecting] = useState(false);

  useEffect(() => {
    if (!reconnecting) {
      setShowReconnecting(false);
      return;
    }
    const timer = window.setTimeout(() => setShowReconnecting(true), RECONNECTING_GRACE_MS);
    return () => window.clearTimeout(timer);
  }, [reconnecting]);

  if (!browserOnline) {
    return (
      <div className="conn-banner conn-banner--offline" role="status" aria-live="polite" aria-atomic="true">
        <span className="conn-banner__overline type-overline">Offline</span>
        <span className="conn-banner__icon">
          <Icon name="wifi-off" size={16} />
        </span>
        <span className="conn-banner__text">You&apos;re offline — messages will be available when you reconnect.</span>
        <Button
          type="button"
          variant="ghost"
          size="sm"
          iconLeft="refresh-cw"
          className="conn-banner__retry"
          onClick={() => reconnectNow()}
        >
          Retry
        </Button>
      </div>
    );
  }

  if (!showReconnecting) return null;

  return (
    <div
      className="conn-banner conn-banner--reconnecting"
      role="status"
      aria-live="polite"
      aria-atomic="true"
      aria-busy="true"
    >
      <span className="conn-banner__overline type-overline">Reconnecting</span>
      <span className="conn-banner__icon">
        <Icon name="loader-circle" size={16} className="spinner" />
      </span>
      <span className="conn-banner__text">Reconnecting…</span>
    </div>
  );
}
