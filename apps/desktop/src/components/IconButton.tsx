// IconButton — compact labelled icon control (COMPONENTS.md §2.2).
// stamp = 4 px radius ink stamp with hard print shadow and the 90 ms press;
// ghost = quiet action with hover wash, no outline/shadow at rest.
// Accessible name is always required (`label`).

import type { ButtonHTMLAttributes, Ref } from 'react';
import { Icon, type IconName } from './Icon';

export type IconButtonVariant = 'ghost' | 'stamp';
export type IconButtonSize = 'sm' | 'md';

export interface IconButtonProps
  extends Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'children' | 'aria-label' | 'type' | 'ref'> {
  label: string;
  icon: IconName;
  variant?: IconButtonVariant;
  size?: IconButtonSize;
  /** When defined, renders aria-pressed and pressed styling (toggle buttons). */
  pressed?: boolean;
  type?: 'button' | 'submit';
  buttonRef?: Ref<HTMLButtonElement>;
}

export function IconButton({
  label,
  icon,
  variant = 'ghost',
  size = 'md',
  pressed,
  type = 'button',
  buttonRef,
  className,
  disabled,
  title,
  ...rest
}: IconButtonProps) {
  const classes = ['icon-btn', `icon-btn--${variant}`, `icon-btn--${size}`, className ?? '']
    .filter(Boolean)
    .join(' ');
  return (
    <button
      {...rest}
      ref={buttonRef}
      type={type}
      className={classes}
      aria-label={label}
      title={title ?? label}
      aria-pressed={pressed}
      disabled={disabled}
    >
      <Icon name={icon} size={size === 'sm' ? 16 : 20} />
    </button>
  );
}
