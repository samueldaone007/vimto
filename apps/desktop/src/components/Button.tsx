// Button — the single action primitive, styled as a Cordial Press stamp:
// 4 px radius, 1.5 px ink outline, hard zero-blur offset print shadow; hover
// lifts −1 px / shadow 4 px on fine pointers; active presses +2 px with the
// shadow collapsed in 90 ms. Variants (COMPONENTS.md §2.1):
//   primary        Cordial solid stamp — the only filled brand action
//   secondary      ink stamp on surface-2
//   ghost          quiet ruled/link action — no outline/shadow at rest
//   danger-outline tonal vermilion stamp for destructive/session entries
//   danger         solid vermilion, only for final destructive commitment
//
// Loading keeps the variant fill + loading label + spinner, sets aria-busy and
// aria-disabled (not native disabled) so keyboard focus stays on the button while
// activation is blocked. Focus stays the separate 2 px / 2 px-offset ring.

import type { ButtonHTMLAttributes, ReactNode, Ref } from 'react';
import { Icon, type IconName } from './Icon';

export type ButtonVariant = 'primary' | 'secondary' | 'ghost' | 'danger-outline' | 'danger';
export type ButtonSize = 'sm' | 'md' | 'lg';

export interface ButtonProps extends Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'type'> {
  variant?: ButtonVariant;
  size?: ButtonSize;
  /** Shows a spinner, sets aria-busy, blocks activation and keeps layout width. */
  loading?: boolean;
  /** Label shown while loading (e.g. "Signing in…"). Falls back to children. */
  loadingLabel?: string;
  iconLeft?: IconName;
  iconRight?: IconName;
  fullWidth?: boolean;
  type?: 'button' | 'submit' | 'reset';
  buttonRef?: Ref<HTMLButtonElement>;
  children: ReactNode;
}

export function Button({
  variant = 'primary',
  size = 'md',
  loading = false,
  loadingLabel,
  iconLeft,
  iconRight,
  fullWidth = false,
  type = 'button',
  buttonRef,
  className,
  disabled = false,
  children,
  onClick,
  ...rest
}: ButtonProps) {
  const iconSize = size === 'sm' ? 16 : 20;
  const blocked = disabled || loading;
  const classes = [
    'button',
    `button--${variant}`,
    `button--${size}`,
    loading ? 'button--loading' : '',
    fullWidth ? 'button--full' : '',
    className ?? '',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <button
      {...rest}
      ref={buttonRef}
      type={type}
      className={classes}
      disabled={disabled}
      aria-disabled={blocked || undefined}
      aria-busy={loading || undefined}
      onClick={(event) => {
        if (blocked) {
          // Loading/disabled: block activation (including implicit form submission).
          event.preventDefault();
          event.stopPropagation();
          return;
        }
        onClick?.(event);
      }}
    >
      {loading ? (
        <Icon name="loader-circle" size={iconSize} className="spinner" />
      ) : iconLeft ? (
        <Icon name={iconLeft} size={iconSize} />
      ) : null}
      <span className="button__label">{loading ? (loadingLabel ?? children) : children}</span>
      {!loading && iconRight ? <Icon name={iconRight} size={iconSize} /> : null}
    </button>
  );
}
