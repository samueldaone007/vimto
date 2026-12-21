// ConnectionStatus — compact realtime status line for the colophon:
// "Live" (connected), "Reconnecting…" (connecting/reconnecting), "Offline"
// (browser offline or realtime idle). Icon + text, never colour alone.

import { Icon, type IconName } from './Icon';
import { useRealtime } from '../features/realtime/RealtimeProvider';

export function ConnectionStatus() {
  const { status, browserOnline } = useRealtime();

  let kind: 'live' | 'reconnecting' | 'offline';
  let label: string;
  let icon: IconName;
  if (!browserOnline || status === 'idle') {
    kind = 'offline';
    label = 'Offline';
    icon = 'wifi-off';
  } else if (status === 'connected') {
    kind = 'live';
    label = 'Live';
    icon = 'wifi';
  } else {
    kind = 'reconnecting';
    label = 'Reconnecting…';
    icon = 'loader-circle';
  }

  return (
    <span
      className={`conn-status conn-status--${kind}`}
      role="status"
      aria-live="polite"
      aria-atomic="true"
      title={`Realtime connection: ${label}`}
    >
      <span className="conn-status__icon">
        <Icon name={icon} size={14} className={kind === 'reconnecting' ? 'spinner' : undefined} />
      </span>
      <span className="conn-status__label">{label}</span>
    </span>
  );
}
