// Role badge — rectangular Azeret Mono stamp badge for community roles.
// Text always carries the meaning; the icon is supplementary decoration.

import type { Role } from '../lib/communities-api';
import { Icon, type IconName } from './Icon';

const ROLE_META: Record<Role, { label: string; icon: IconName }> = {
  owner: { label: 'Owner', icon: 'lock' },
  admin: { label: 'Admin', icon: 'shield' },
  member: { label: 'Member', icon: 'user' },
};

export function RoleBadge({ role, className }: { role: Role; className?: string }) {
  const meta = ROLE_META[role];
  return (
    <span className={['badge', 'role-badge', `role-badge--${role}`, className ?? ''].filter(Boolean).join(' ')}>
      <Icon name={meta.icon} size={12} />
      {meta.label}
    </span>
  );
}

export function roleLabel(role: Role): string {
  return ROLE_META[role].label;
}
