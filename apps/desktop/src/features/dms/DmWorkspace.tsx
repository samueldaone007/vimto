// DmWorkspace — desktop two-pane Direct Messages view: conversation list
// (~280 px) + active chat pane. With no conversation selected the chat pane
// shows a quiet placeholder that links back to Friends.

import type { PublicUser } from '../../lib/auth-api';
import { EmptyState } from '../../components/EmptyState';
import { DmChat } from './DmChat';
import { DmConversationList } from './DmConversationList';
import type { DmsController } from './useDms';

export interface DmWorkspaceProps {
  dms: DmsController;
  user: PublicUser;
  onOpenFriends: () => void;
}

export function DmWorkspace({ dms, user, onOpenFriends }: DmWorkspaceProps) {
  return (
    <div className="dms dms--desktop">
      <DmConversationList
        conversations={dms.conversations}
        status={dms.listStatus}
        error={dms.listError}
        selectedId={dms.selectedId}
        currentUserId={user.id}
        onSelect={dms.selectConversation}
        onRetry={dms.retryList}
        onOpenFriends={onOpenFriends}
      />
      <div className="dms__chat-pane">
        {dms.selectedId ? (
          <DmChat key={dms.selectedId} dms={dms} currentUser={user} />
        ) : (
          <div className="dm-placeholder">
            <EmptyState
              title="Your messages"
              body="Pick a conversation, or message a friend to start chatting."
              headingLevel={2}
              primaryAction={{ label: 'Message a friend', iconLeft: 'users', onClick: onOpenFriends }}
            />
          </div>
        )}
      </div>
    </div>
  );
}
