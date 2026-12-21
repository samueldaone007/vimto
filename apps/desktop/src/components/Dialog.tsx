// Dialog — accessible modal dialog / bottom sheet (COMPONENTS.md §2.9–2.10).
// Portaled to <body>; role="dialog" aria-modal; 2 px focus ring; Escape cancels
// (unless disabled/busy); scrim click closes standard dialogs only; Tab is
// trapped; background (#root and any dialog underneath) is inert; body scroll
// is locked; focus moves to [data-autofocus] / initialFocusRef / the panel and
// returns to the opener on close. Only the topmost dialog handles keys.
// Under 768 px CSS docks the panel to the bottom as a sheet.

import { useEffect, useId, useRef, type ReactNode, type RefObject } from 'react';
import { createPortal } from 'react-dom';
import { IconButton } from './IconButton';

export type DialogSize = 'sm' | 'md' | 'lg' | 'xl';
export type DialogVariant = 'standard' | 'confirm';

export interface DialogProps {
  open: boolean;
  onClose: () => void;
  title: string;
  overline?: string;
  description?: string;
  size?: DialogSize;
  variant?: DialogVariant;
  /** Escape closes the dialog. Defaults to true (ignored while `busy`). */
  closeOnEsc?: boolean;
  /** Scrim click closes the dialog. Defaults to true for standard, false for confirm. */
  closeOnScrim?: boolean;
  /** Request in flight: blocks dismissal and sets aria-busy on the panel. */
  busy?: boolean;
  initialFocusRef?: RefObject<HTMLElement | null>;
  footer?: ReactNode;
  children: ReactNode;
}

interface StackEntry {
  id: string;
  panel: HTMLElement | null;
}

const dialogStack: StackEntry[] = [];
const FOCUSABLE_SELECTOR = [
  'a[href]',
  'button:not([disabled])',
  'input:not([disabled]):not([type="hidden"])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

function setInert(element: HTMLElement | null, value: boolean): void {
  if (!element) return;
  if (value) element.setAttribute('inert', '');
  else element.removeAttribute('inert');
}

function getFocusable(panel: HTMLElement): HTMLElement[] {
  return Array.from(panel.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR)).filter(
    (element) => element.getAttribute('aria-disabled') !== 'true' || element.tabIndex >= 0,
  );
}

export function Dialog({
  open,
  onClose,
  title,
  overline,
  description,
  size = 'md',
  variant = 'standard',
  closeOnEsc = true,
  closeOnScrim = variant === 'standard',
  busy = false,
  initialFocusRef,
  footer,
  children,
}: DialogProps) {
  const generatedId = useId();
  const titleId = `${generatedId}-title`;
  const descId = `${generatedId}-desc`;
  const panelRef = useRef<HTMLDivElement | null>(null);

  // Latest props without re-running the open/close effect on every render.
  const latest = useRef({ onClose, closeOnEsc, closeOnScrim, busy, initialFocusRef, variant });
  latest.current = { onClose, closeOnEsc, closeOnScrim, busy, initialFocusRef, variant };

  useEffect(() => {
    if (!open) return;
    const panel = panelRef.current;
    if (!panel) return;
    const dialogId = `${generatedId}-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
    const opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    const root = document.getElementById('root');
    const previousTop = dialogStack.length > 0 ? dialogStack[dialogStack.length - 1] : null;
    const previousOverflow = document.body.style.overflow;

    // Activate this dialog: push on the stack, inert everything underneath.
    dialogStack.push({ id: dialogId, panel });
    setInert(root, true);
    if (previousTop?.panel) setInert(previousTop.panel, true);
    document.body.style.overflow = 'hidden';

    // Initial focus.
    const target =
      latest.current.initialFocusRef?.current ??
      panel.querySelector<HTMLElement>('[data-autofocus]') ??
      panel;
    target.focus({ preventScroll: true });

    const onKeyDown = (event: KeyboardEvent): void => {
      const top = dialogStack[dialogStack.length - 1];
      if (!top || top.id !== dialogId) return;
      // An open Menu portaled from inside this dialog owns Escape/Tab/arrows.
      const target = event.target instanceof Element ? event.target : null;
      if (target?.closest('.menu')) return;
      if (event.key === 'Escape') {
        if (latest.current.closeOnEsc && !latest.current.busy) {
          event.preventDefault();
          event.stopPropagation();
          latest.current.onClose();
        }
        return;
      }
      if (event.key !== 'Tab') return;
      const currentPanel = panelRef.current;
      if (!currentPanel) return;
      const focusable = getFocusable(currentPanel);
      if (focusable.length === 0) {
        event.preventDefault();
        currentPanel.focus({ preventScroll: true });
        return;
      }
      const first = focusable[0] as HTMLElement;
      const last = focusable[focusable.length - 1] as HTMLElement;
      const active = document.activeElement;
      if (event.shiftKey) {
        if (active === first || !currentPanel.contains(active)) {
          event.preventDefault();
          last.focus();
        }
      } else if (active === last || !currentPanel.contains(active)) {
        event.preventDefault();
        first.focus();
      }
    };

    document.addEventListener('keydown', onKeyDown, true);

    return () => {
      document.removeEventListener('keydown', onKeyDown, true);
      const index = dialogStack.findIndex((entry) => entry.id === dialogId);
      if (index >= 0) dialogStack.splice(index, 1);
      const newTop = dialogStack.length > 0 ? dialogStack[dialogStack.length - 1] : null;
      if (newTop?.panel) setInert(newTop.panel, false);
      if (dialogStack.length === 0) {
        setInert(root, false);
        document.body.style.overflow = previousOverflow;
      }
      // Return focus to the opener when it still exists; otherwise a fallback target.
      if (opener && opener.isConnected) {
        opener.focus({ preventScroll: true });
      } else {
        const fallback = document.querySelector<HTMLElement>('[data-dialog-fallback]');
        fallback?.focus({ preventScroll: true });
      }
    };
    // Effect intentionally runs only when `open` changes.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, generatedId]);

  if (!open) return null;

  const panelClasses = [
    'dialog__panel',
    `dialog__panel--${size}`,
    variant === 'confirm' ? 'dialog__panel--confirm' : '',
  ]
    .filter(Boolean)
    .join(' ');

  return createPortal(
    <div className="dialog">
      <div
        className="dialog__scrim"
        onClick={(event) => {
          if (event.target !== event.currentTarget) return;
          if (closeOnScrim && !busy) onClose();
        }}
      >
        <div
          ref={panelRef}
          className={panelClasses}
          role="dialog"
          aria-modal="true"
          aria-labelledby={titleId}
          aria-describedby={description ? descId : undefined}
          aria-busy={busy || undefined}
          tabIndex={-1}
        >
          <header className="dialog__header">
            <div className="dialog__heading">
              {overline ? <p className="dialog__overline type-overline">{overline}</p> : null}
              <h2 id={titleId} className="dialog__title">
                {title}
              </h2>
              {description ? (
                <p id={descId} className="dialog__desc">
                  {description}
                </p>
              ) : null}
            </div>
            {variant === 'standard' ? (
              <IconButton label="Close" icon="x" variant="ghost" onClick={onClose} disabled={busy} />
            ) : null}
          </header>
          <div className="dialog__body">{children}</div>
          {footer ? <footer className="dialog__footer">{footer}</footer> : null}
        </div>
      </div>
    </div>,
    document.body,
  );
}
