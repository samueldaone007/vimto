// Profile dialog — reuses the ProfileEditor inside a centered dialog, with the
// session persistence note and backend health line kept visible.

import type { ProfilePatch, PublicUser } from '../../lib/auth-api';
import type { PushToast } from '../../lib/push';
import { Dialog } from '../../components/Dialog';
import { HealthIndicator } from './HealthIndicator';
import { CallNotificationsRow } from './CallNotificationsRow';
import { AudioDevicesSection } from './AudioDevicesSection';
import { SoundSettingsSection } from './SoundSettingsSection';
import { ProfileEditor } from './ProfileEditor';
import { SessionPersistenceNote } from '../auth/SessionPersistenceNote';

export interface ProfileDialogProps {
  open: boolean;
  user: PublicUser;
  sessionPersisted: boolean;
  pushToast: PushToast;
  onClose: () => void;
  onSave: (patch: ProfilePatch) => Promise<PublicUser>;
}

export function ProfileDialog({ open, user, sessionPersisted, pushToast, onClose, onSave }: ProfileDialogProps) {
  return (
    <Dialog open={open} onClose={onClose} title="Profile" size="lg">
      <div className="profile-dialog">
        <ProfileEditor embedded user={user} onSave={onSave} />
        <CallNotificationsRow pushToast={pushToast} />
        <AudioDevicesSection />
        <SoundSettingsSection />
        <div className="profile-dialog__meta">
          <SessionPersistenceNote persisted={sessionPersisted} className="profile-dialog__note" />
          <HealthIndicator />
        </div>
      </div>
    </Dialog>
  );
}
