// Authenticated Phase 2 shell — Communities, channels, members and roles.
// Replaces the Phase 1 placeholder with the Cordial Press workspace while
// keeping the Profile editor, sign out, browser memory-only note and health
// colophon. Messaging arrives in Phase 4; voice channels in a later phase.

import type { ProfilePatch, PublicUser } from '../../lib/auth-api';
import { CommunitiesWorkspace } from '../communities/Workspace';

interface AuthenticatedShellProps {
  user: PublicUser;
  sessionPersisted: boolean;
  onSignOut: () => Promise<void>;
  onUpdateProfile: (patch: ProfilePatch) => Promise<PublicUser>;
}

export function AuthenticatedShell({
  user,
  sessionPersisted,
  onSignOut,
  onUpdateProfile,
}: AuthenticatedShellProps) {
  return (
    <CommunitiesWorkspace
      user={user}
      sessionPersisted={sessionPersisted}
      onSignOut={onSignOut}
      onUpdateProfile={onUpdateProfile}
    />
  );
}
