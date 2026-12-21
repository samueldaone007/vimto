// Button — the single action primitive.
// Rounded 8 px with 1 px hairline borders and 120 ms ease-out state changes.
// Variants:
//   primary        carmine filled action (white text)
//   secondary      surface-container-high with hairline border
//   ghost          quiet text action — no fill at rest
//   danger-outline tonal error-tinted secondary action
//   danger         solid error action for final destructive commitments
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
