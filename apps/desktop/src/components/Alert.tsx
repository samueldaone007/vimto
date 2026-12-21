// Alert callout — tonal status surface with icon + text (never color alone).
// Errors and warnings use role="alert"; success/info use role="status".
// Pass a ref + tabIndex={-1} when keyboard focus should move to the callout.

import type { ReactNode, Ref } from 'react';
import { Icon, type IconName } from './Icon';

export type AlertTone = 'danger' | 'warning' | 'success' | 'info';

export interface AlertProps {
  tone: AlertTone;
  icon?: IconName;
  children: ReactNode;
  role?: 'alert' | 'status';
  tabIndex?: number;
  alertRef?: Ref<HTMLDivElement>;
  className?: string;
}

const TONE_ICON: Record<AlertTone, IconName> = {
  danger: 'triangle-alert',
  warning: 'triangle-alert',
  success: 'check',
  info: 'info',
};

const TONE_ROLE: Record<AlertTone, 'alert' | 'status'> = {
  danger: 'alert',
  warning: 'alert',
  success: 'status',
  info: 'status',
};

export function Alert({ tone, icon, children, role, tabIndex, alertRef, className }: AlertProps) {
  const resolvedRole = role ?? TONE_ROLE[tone];
  return (
    <div
      ref={alertRef}
      className={['alert', `alert--${tone}`, className ?? ''].filter(Boolean).join(' ')}
      role={resolvedRole}
      aria-atomic="true"
      tabIndex={tabIndex}
    >
      <span className="alert__icon">
        <Icon name={icon ?? TONE_ICON[tone]} size={20} />
      </span>
      <div className="alert__body">{children}</div>
    </div>
  );
}
