// UnreadDropMarker — the 8 px CordialDrop used as the unread shape on channel
// rows. Purely decorative here: the channel row's accessible name carries
// ", unread" so unread state is never colour/shape-only.

import { CordialDrop } from './CordialMotifs';

export function UnreadDropMarker({ className }: { className?: string }) {
  return (
    <span className={['unread-drop', className ?? ''].filter(Boolean).join(' ')} aria-hidden="true">
      <CordialDrop className="unread-drop__drop" size={8} />
    </span>
  );
}
