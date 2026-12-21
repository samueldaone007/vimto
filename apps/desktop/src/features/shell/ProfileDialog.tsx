// Profile dialog — reuses the Phase 1 ProfileEditor inside a centered dialog,
// with the browser memory-only note and server health colophon kept visible.

import type { ProfilePatch, PublicUser } from '../../lib/auth-api';
import { Dialog } from '../../components/Dialog';
import { Icon } from '../../components/Icon';
import { HealthIndicator } from './HealthIndicator';
import { ProfileEditor } from './ProfileEditor';

export interface ProfileDialogProps {
  open: boolean;
  user: PublicUser;
  sessionPersisted: boolean;
  onClose: () => void;
  onSave: (patch: ProfilePatch) => Promise<PublicUser>;
}

export function ProfileDialog({ open, user, sessionPersisted, onClose, onSave }: ProfileDialogProps) {
  return (
    <Dialog open={open} onClose={onClose} title="Profile" overline="You · Private cellar" size="lg">
      <div className="profile-dialog">
        <ProfileEditor embedded user={user} onSave={onSave} />
        <div className="profile-dialog__meta">
          {!sessionPersisted ? (
            <p className="session-note profile-dialog__memory">
              <Icon name="info" size={16} />
              <span>This session is kept in memory only and ends when you reload the app.</span>
            </p>
          ) : null}
          <div className="profile-dialog__colophon">
            <HealthIndicator />
            <span className="profile-dialog__folio type-overline" aria-hidden="true">
              Vimto · Cordial Press
            </span>
          </div>
        </div>
      </div>
    </Dialog>
  );
}
