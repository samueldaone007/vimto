// ConfirmDialog — stamped destructive confirmation built on Dialog
// (COMPONENTS.md §2.9; UX_SPEC destructive confirms): Cancel is focused first,
// Escape cancels unless the request is in flight, scrim clicks never close,
// and the final action is a solid vermilion stamp with a destructive icon.

import { useRef, type ReactNode } from 'react';
import { Alert } from './Alert';
import { Button } from './Button';
import { Dialog } from './Dialog';
import type { IconName } from './Icon';

export interface ConfirmDialogProps {
  open: boolean;
  title: string;
  body: string;
  confirmLabel: string;
  loadingLabel?: string;
  cancelLabel?: string;
  icon?: IconName;
  busy?: boolean;
  error?: string | null;
  confirmDisabled?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
  /** Extra fields between the message and the actions (e.g. type-to-confirm). */
  children?: ReactNode;
}

export function ConfirmDialog({
  open,
  title,
  body,
  confirmLabel,
  loadingLabel,
  cancelLabel = 'Cancel',
  icon = 'trash-2',
  busy = false,
  error = null,
  confirmDisabled = false,
  onConfirm,
  onCancel,
  children,
}: ConfirmDialogProps) {
  const cancelRef = useRef<HTMLButtonElement | null>(null);
  return (
    <Dialog
      open={open}
      onClose={onCancel}
      title={title}
      variant="confirm"
      size="sm"
      closeOnEsc={!busy}
      closeOnScrim={false}
      busy={busy}
      initialFocusRef={cancelRef}
      footer={
        <>
          <Button type="button" variant="secondary" size="md" buttonRef={cancelRef} disabled={busy} onClick={onCancel}>
            {cancelLabel}
          </Button>
          <Button
            type="button"
            variant="danger"
            size="md"
            iconLeft={icon}
            loading={busy}
            loadingLabel={loadingLabel ?? `${confirmLabel}…`}
            disabled={confirmDisabled}
            onClick={onConfirm}
          >
            {confirmLabel}
          </Button>
        </>
      }
    >
      <p className="confirm__body">{body}</p>
      {children}
      {error ? (
        <Alert tone="danger" icon="triangle-alert" role="alert">
          <p>{error}</p>
        </Alert>
      ) : null}
    </Dialog>
  );
}
