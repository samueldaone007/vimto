// PresenceIndicator — status dot + visible label + accessible name.
// online = solid success dot, offline = muted dot, unknown = subtle dot while
// offline. Always paired with text (never colour alone).

export type PresenceStatus = 'online' | 'offline' | 'unknown';

export function presenceVisibleLabel(status: PresenceStatus): string {
  if (status === 'online') return 'Online';
  if (status === 'offline') return 'Offline';
  return 'Unknown';
}

export function presenceAriaLabel(status: PresenceStatus): string {
  if (status === 'online') return 'Online';
  if (status === 'offline') return 'Offline';
  return 'Presence unavailable while offline';
}

export function PresenceIndicator({ status, className }: { status: PresenceStatus; className?: string }) {
  const aria = presenceAriaLabel(status);
  return (
    <span
      className={['presence-indicator', `presence-indicator--${status}`, className ?? ''].filter(Boolean).join(' ')}
      role="img"
      aria-label={aria}
      title={aria}
    >
      <span className="presence-indicator__dot" aria-hidden="true" />
      <span className="presence-indicator__label" aria-hidden="true">
        {presenceVisibleLabel(status)}
      </span>
    </span>
  );
}
