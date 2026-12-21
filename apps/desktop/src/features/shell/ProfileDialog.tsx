// Profile dialog — reuses the Phase 1 ProfileEditor inside a centered dialog,
// with the browser memory-only note and server health colophon kept visible.

import type { ProfilePatch, PublicUser } from '../../lib/auth-api';
import { Dialog } from '../../components/Dialog';
import { HealthIndicator } from './HealthIndicator';
import { ProfileEditor } from './ProfileEditor';
import { SessionPersistenceNote } from '../auth/SessionPersistenceNote';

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
          <SessionPersistenceNote persisted={sessionPersisted} className="profile-dialog__memory" />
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
