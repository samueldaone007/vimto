// Toast notifications — small pasted notice stamps (COMPONENTS.md §2.11).
// Portaled to <body> so they stay outside the inert #root while a dialog is
// open. Info/success use role="status"; errors use role="alert". Toasts never
// steal focus and auto-dismiss (3.2 s info/success, 5 s errors).

import { useCallback, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon, type IconName } from './Icon';

export type ToastTone = 'info' | 'success' | 'error';

export interface ToastItem {
  id: number;
  tone: ToastTone;
  message: string;
}

const TOAST_ICON: Record<ToastTone, IconName> = {
  info: 'info',
  success: 'check',
  error: 'triangle-alert',
};

export function useToasts(): {
  toasts: ToastItem[];
  pushToast: (tone: ToastTone, message: string) => void;
  dismissToast: (id: number) => void;
} {
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const nextId = useRef(1);
  const timers = useRef(new Map<number, number>());

  const dismissToast = useCallback((id: number): void => {
    setToasts((current) => current.filter((toast) => toast.id !== id));
    const timer = timers.current.get(id);
    if (timer !== undefined) {
      window.clearTimeout(timer);
      timers.current.delete(id);
    }
  }, []);

  const pushToast = useCallback(
    (tone: ToastTone, message: string): void => {
      const id = nextId.current++;
      setToasts((current) => [...current.slice(-2), { id, tone, message }]);
      const timer = window.setTimeout(() => dismissToast(id), tone === 'error' ? 5000 : 3200);
      timers.current.set(id, timer);
    },
    [dismissToast],
  );

  useEffect(() => {
    const map = timers.current;
    return () => {
      map.forEach((timer) => window.clearTimeout(timer));
      map.clear();
    };
  }, []);

  return { toasts, pushToast, dismissToast };
}

interface ToastRegionProps {
  toasts: ToastItem[];
  onDismiss: (id: number) => void;
}

export function ToastRegion({ toasts, onDismiss }: ToastRegionProps) {
  if (typeof document === 'undefined') return null;
  return createPortal(
    <div className="toast-region" role="region" aria-label="Notifications">
      {toasts.map((toast) => (
        <div
          key={toast.id}
          className={`toast toast--${toast.tone}`}
          role={toast.tone === 'error' ? 'alert' : 'status'}
          aria-live={toast.tone === 'error' ? 'assertive' : 'polite'}
          aria-atomic="true"
        >
          <span className="toast__icon">
            <Icon name={TOAST_ICON[toast.tone]} size={16} />
          </span>
          <span className="toast__message">{toast.message}</span>
          {toast.tone === 'error' ? (
            <button
              type="button"
              className="toast__dismiss"
              aria-label="Dismiss notification"
              onClick={() => onDismiss(toast.id)}
            >
              <Icon name="x" size={16} />
            </button>
          ) : null}
        </div>
      ))}
    </div>,
    document.body,
  );
}
