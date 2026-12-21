// TypingIndicator — reserved line above the composer: three small animated dots
// plus caption text. Never shows self. A separate visually hidden polite live
// region announces only the transition from hidden to visible.

import { useEffect, useRef, useState } from 'react';

export interface TypingUser {
  id: string;
  displayName: string;
}

export function typingIndicatorText(users: TypingUser[]): string {
  if (users.length === 0) return '';
  if (users.length === 1) return `${users[0]?.displayName ?? 'Someone'} is typing…`;
  if (users.length === 2) return `${users[0]?.displayName ?? 'Someone'} and ${users[1]?.displayName ?? 'Someone'} are typing…`;
  return 'Several people are typing…';
}

export function TypingIndicator({ users }: { users: TypingUser[] }) {
  const text = typingIndicatorText(users);
  const [announcement, setAnnouncement] = useState('');
  const wasVisibleRef = useRef(false);

  useEffect(() => {
    const visible = users.length > 0;
    if (visible && !wasVisibleRef.current) setAnnouncement(typingIndicatorText(users));
    else if (!visible && wasVisibleRef.current) setAnnouncement('');
    wasVisibleRef.current = visible;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [users.length]);

  return (
    <div className="typing-line">
      {users.length > 0 ? (
        <div className="typing-line__visual" aria-hidden="true">
          <span className="typing-line__dots">
            <span className="typing-dot" />
            <span className="typing-dot" />
            <span className="typing-dot" />
          </span>
          <span className="typing-line__text">{text}</span>
        </div>
      ) : null}
      <span className="visually-hidden" role="status" aria-live="polite" aria-atomic="true">
        {announcement}
      </span>
    </div>
  );
}
