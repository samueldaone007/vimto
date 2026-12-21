// Authenticated Phase 2 shell — Communities, channels, members and roles.
// Signed-in workspace shell: communities, channels, friends, voice and calls.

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
