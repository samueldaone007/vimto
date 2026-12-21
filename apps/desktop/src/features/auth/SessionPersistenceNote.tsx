// Session persistence note shared by the desktop sidebar, compact bar, wide
// empty shell and profile dialog.
// - Hosted web cookie mode: concise cookie note (never "memory only").
// - Tauri / browser dev: the existing memory-only note appears only when the
//   session is not persisted (keyring failed or browser preview).
import { Icon } from '../../components/Icon';
import { usesWebCookieSessions } from '../../lib/session-mode';

export interface SessionPersistenceNoteProps {
  persisted: boolean;
  className?: string;
}

export function SessionPersistenceNote({ persisted, className }: SessionPersistenceNoteProps) {
  const cookieMode = usesWebCookieSessions();
  if (!cookieMode && persisted) return null;
  const classes = ['session-note', className ?? ''].filter(Boolean).join(' ');
  if (cookieMode) {
    return (
      <p className={classes}>
        <Icon name="lock" size={16} />
        <span>This session is kept by a secure HttpOnly cookie in this browser.</span>
      </p>
    );
  }
  return (
    <p className={classes}>
      <Icon name="info" size={16} />
      <span>This session is kept in memory only and ends when you reload the app.</span>
    </p>
  );
}
