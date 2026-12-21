// Community settings (owner/admin only) — M7 with the Phase 2 additions:
//   General  — rename, description, icon URL (PATCH only changed; null clears)
//   Invites  — invite-code stamp box + Copy + Rotate confirmation
//   Members  — search, role-grouped ledger, role/kick/transfer actions,
//              leave (non-owner) and the owner-only danger zone (delete)
//   Channels — add / edit / delete channels with next-channel selection
// Members never see the entry point; a defensive guard renders a permission
// message if the dialog is somehow open for a member.

import { useCallback, useEffect, useRef, useState, type FormEvent } from 'react';
import type { Channel, Community, CommunityMember, CreateChannelInput, UpdateChannelPatch, UpdateCommunityPatch } from '../../lib/communities-api';
import {
  listMembers,
  removeMember,
  rotateInviteCode,
  updateMemberRole,
} from '../../lib/communities-api';
import type { PublicUser } from '../../lib/auth-api';
import { Alert } from '../../components/Alert';
import { Avatar } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { ConfirmDialog } from '../../components/ConfirmDialog';
import { CopyField, groupCode } from '../../components/CopyField';
import { Dialog } from '../../components/Dialog';
import { ErrorState } from '../../components/ErrorState';
import { Icon } from '../../components/Icon';
import { Menu } from '../../components/Menu';
import { MemberRow, type MemberAction } from '../../components/MemberRow';
import { RoleBadge } from '../../components/RoleBadge';
import { ChannelListSkeleton } from '../../components/Skeleton';
import { Tabs, type TabDef } from '../../components/Tabs';
import { TextField, TextareaField } from '../../components/TextField';
import { describeActionError, describeLoadFailure, isAbortError, isSessionExpiredError } from '../auth/error-copy';
import { useRealtime } from '../realtime/RealtimeProvider';
import { focusOnNextFrame } from '../auth/focus';
import { CreateChannelDialog, EditChannelDialog } from './ChannelDialogs';
import type { WorkspaceController } from './useWorkspace';
import {
  COMMUNITY_NAME_MAX,
  DESCRIPTION_MAX,
  ICON_URL_MAX,
  validateCommunityName,
  validateDescription,
  validateIconUrl,
} from './validation';

export type SettingsTab = 'general' | 'invites' | 'members' | 'channels';

const SETTINGS_TABS: Array<TabDef<SettingsTab>> = [
  { id: 'general', label: 'General' },
  { id: 'invites', label: 'Invites' },
  { id: 'members', label: 'Members' },
  { id: 'channels', label: 'Channels' },
];

const TAB_ID_BASE = 'community-settings';

export interface CommunitySettingsDialogProps {
  open: boolean;
  initialTab?: SettingsTab;
  currentUser: PublicUser;
  workspace: WorkspaceController;
  onClose: () => void;
}

export function CommunitySettingsDialog({
  open,
  initialTab = 'general',
  currentUser,
  workspace,
  onClose,
}: CommunitySettingsDialogProps) {
  const [tab, setTab] = useState<SettingsTab>(initialTab);
  const community = workspace.selectedCommunity;
  const index = workspace.communities.findIndex((item) => item.id === community?.id);
  const pad = String(index + 1).padStart(2, '0');

  useEffect(() => {
    if (open) setTab(initialTab);
  }, [open, initialTab]);

  if (!community) return null;

  const permitted = community.role === 'owner' || community.role === 'admin';

  return (
    <Dialog open={open} onClose={onClose} title="Community settings" overline="Administration" size="xl">
      {!permitted ? (
        <div className="settings-denied">
          <Alert tone="danger" icon="lock">
            <p>You don’t have permission to manage this community.</p>
          </Alert>
          <div className="dialog-actions">
            <Button type="button" variant="secondary" size="md" onClick={onClose}>
              Back
            </Button>
          </div>
        </div>
      ) : (
        <div className="settings">
          <div className="settings-community">
            <Avatar name={community.name} url={community.icon_url} size="md" />
            <div className="settings-community__text">
              <p className="settings-community__overline type-overline">Community {pad}</p>
              <p className="settings-community__name">{community.name}</p>
            </div>
            <RoleBadge role={community.role} className="settings-community__role" />
          </div>

          <Tabs tabs={SETTINGS_TABS} value={tab} onChange={setTab} ariaLabel="Community settings sections" idBase={TAB_ID_BASE} />

          <div
            className="settings__panel"
            role="tabpanel"
            id={`${TAB_ID_BASE}-panel-${tab}`}
            aria-labelledby={`${TAB_ID_BASE}-tab-${tab}`}
          >
            {tab === 'general' ? (
              <GeneralTab community={community} onUpdate={workspace.updateCommunityDetails} />
            ) : null}
            {tab === 'invites' ? (
              <InvitesTab community={community} storeCommunity={workspace.storeCommunity} pushToast={workspace.pushToast} />
            ) : null}
            {tab === 'members' ? (
              <MembersTab
                community={community}
                currentUser={currentUser}
                refreshCommunities={workspace.refreshCommunities}
                deleteCommunityAndSelect={workspace.deleteCommunityAndSelect}
                leaveCommunity={workspace.leaveCommunity}
                pushToast={workspace.pushToast}
                onClose={onClose}
                syncToken={workspace.memberSyncToken}
              />
            ) : null}
            {tab === 'channels' ? <ChannelsTab workspace={workspace} /> : null}
          </div>
        </div>
      )}
    </Dialog>
  );
}

// ===========================================================================
// General tab
// ===========================================================================

interface GeneralErrors {
  name?: string | undefined;
  description?: string | undefined;
  iconUrl?: string | undefined;
}

function GeneralTab({
  community,
  onUpdate,
}: {
  community: Community;
  onUpdate: (patch: UpdateCommunityPatch) => Promise<Community>;
}) {
  const [name, setName] = useState(community.name);
  const [description, setDescription] = useState(community.description ?? '');
  const [iconUrl, setIconUrl] = useState(community.icon_url ?? '');
  const [errors, setErrors] = useState<GeneralErrors>({});
  const [alert, setAlert] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const [saving, setSaving] = useState(false);

  const nameRef = useRef<HTMLInputElement | null>(null);
  const descriptionRef = useRef<HTMLTextAreaElement | null>(null);
  const iconRef = useRef<HTMLInputElement | null>(null);
  const alertRef = useRef<HTMLDivElement | null>(null);
  const focusAlertNext = useRef(false);

  useEffect(() => {
    setName(community.name);
    setDescription(community.description ?? '');
    setIconUrl(community.icon_url ?? '');
    setErrors({});
  }, [community.id, community.name, community.description, community.icon_url]);

  useEffect(() => {
    if (focusAlertNext.current && alert) {
      focusAlertNext.current = false;
      focusOnNextFrame(alertRef.current);
    }
  }, [alert]);

  const trimmedName = name.trim();
  const trimmedDescription = description.trim();
  const trimmedIcon = iconUrl.trim();
  const dirty =
    trimmedName !== community.name ||
    trimmedDescription !== (community.description ?? '') ||
    trimmedIcon !== (community.icon_url ?? '');

  function handleNameChange(next: string): void {
    setName(next);
    setSaved(false);
    if (alert) setAlert(null);
    if (errors.name) setErrors((prev) => ({ ...prev, name: validateCommunityName(next) }));
  }

  function handleDescriptionChange(next: string): void {
    setDescription(next);
    setSaved(false);
    if (alert) setAlert(null);
    if (errors.description) setErrors((prev) => ({ ...prev, description: validateDescription(next) }));
  }

  function handleIconChange(next: string): void {
    setIconUrl(next);
    setSaved(false);
    if (alert) setAlert(null);
    if (errors.iconUrl) setErrors((prev) => ({ ...prev, iconUrl: validateIconUrl(next) }));
  }

  function discard(): void {
    setName(community.name);
    setDescription(community.description ?? '');
    setIconUrl(community.icon_url ?? '');
    setErrors({});
    setAlert(null);
    setSaved(false);
  }

  async function handleSubmit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (saving) return;
    const nextErrors: GeneralErrors = {
      name: validateCommunityName(name),
      description: validateDescription(description),
      iconUrl: validateIconUrl(iconUrl),
    };
    setErrors(nextErrors);
    if (nextErrors.name || nextErrors.description || nextErrors.iconUrl) {
      focusOnNextFrame(
        nextErrors.name ? nameRef.current : nextErrors.description ? descriptionRef.current : iconRef.current,
      );
      return;
    }

    const patch: UpdateCommunityPatch = {};
    if (trimmedName !== community.name) patch.name = trimmedName;
    if (trimmedDescription !== (community.description ?? '')) {
      patch.description = trimmedDescription.length === 0 ? null : trimmedDescription;
    }
    if (trimmedIcon !== (community.icon_url ?? '')) {
      patch.icon_url = trimmedIcon.length === 0 ? null : trimmedIcon;
    }
    if (Object.keys(patch).length === 0) return;

    setSaving(true);
    setAlert(null);
    setSaved(false);
    try {
      await onUpdate(patch);
      setSaved(true);
    } catch (error) {
      if (isSessionExpiredError(error)) return;
      focusAlertNext.current = true;
      setAlert(describeActionError(error, "Couldn't save the community. Try again."));
    } finally {
      setSaving(false);
    }
  }

  return (
    <form className="form settings-form" onSubmit={handleSubmit} noValidate aria-busy={saving || undefined}>
      {saved ? (
        <Alert tone="success" icon="check" role="status">
          <p>Community updated.</p>
        </Alert>
      ) : null}
      {alert ? (
        <Alert tone="danger" icon="triangle-alert" alertRef={alertRef} tabIndex={-1}>
          <p>{alert}</p>
        </Alert>
      ) : null}

      <TextField
        label="Community name"
        name="settings_community_name"
        index="01"
        value={name}
        onChange={handleNameChange}
        onBlur={(value) => setErrors((prev) => ({ ...prev, name: validateCommunityName(value) }))}
        error={errors.name}
        helperText={`1–${COMMUNITY_NAME_MAX} characters.`}
        required
        readOnly={saving}
        autoComplete="off"
        inputRef={nameRef}
      />

      <TextareaField
        label="Description"
        name="settings_community_description"
        index="02"
        value={description}
        onChange={handleDescriptionChange}
        onBlur={(value) => setErrors((prev) => ({ ...prev, description: validateDescription(value) }))}
        error={errors.description}
        helperText={`Optional. Clear the field to remove the description. Up to ${DESCRIPTION_MAX} characters.`}
        placeholder="A quiet corner for…"
        maxLength={DESCRIPTION_MAX}
        showCounter
        rows={3}
        readOnly={saving}
        textareaRef={descriptionRef}
      />

      <TextField
        label="Icon URL"
        name="settings_community_icon_url"
        index="03"
        type="url"
        value={iconUrl}
        onChange={handleIconChange}
        onBlur={(value) => setErrors((prev) => ({ ...prev, iconUrl: validateIconUrl(value) }))}
        error={errors.iconUrl}
        helperText={`Optional. Clear the field to remove the icon. A direct image link (http or https, up to ${ICON_URL_MAX} characters).`}
        placeholder="https://…"
        inputMode="url"
        autoComplete="url"
        autoCapitalize="none"
        autoCorrect="off"
        spellCheck={false}
        readOnly={saving}
        inputRef={iconRef}
      />

      <div className="dialog-actions dialog-actions--start">
        <Button
          type="submit"
          variant="primary"
          size="md"
          loading={saving}
          loadingLabel="Saving changes…"
          disabled={!dirty}
        >
          Save changes
        </Button>
        <Button type="button" variant="ghost" size="md" disabled={!dirty || saving} onClick={discard}>
          Discard changes
        </Button>
      </div>
    </form>
  );
}

// ===========================================================================
// Invites tab
// ===========================================================================

function InvitesTab({
  community,
  storeCommunity,
  pushToast,
}: {
  community: Community;
  storeCommunity: (community: Community) => void;
  pushToast: (tone: 'info' | 'success' | 'error', message: string) => void;
}) {
  const [rotateOpen, setRotateOpen] = useState(false);
  const [rotating, setRotating] = useState(false);
  const [rotateError, setRotateError] = useState<string | null>(null);
  const [announcement, setAnnouncement] = useState('');
  const codeRef = useRef<HTMLInputElement | null>(null);
  const focusCodeNext = useRef(false);
  const code = community.invite_code;

  useEffect(() => {
    if (focusCodeNext.current && code) {
      focusCodeNext.current = false;
      focusOnNextFrame(codeRef.current);
    }
  }, [code]);

  async function handleRotate(): Promise<void> {
    if (rotating || !code) return;
    setRotating(true);
    setRotateError(null);
    try {
      const updated = await rotateInviteCode(community.id);
      storeCommunity(updated);
      setRotateOpen(false);
      focusCodeNext.current = true;
      setAnnouncement('Invite code rotated. The old code no longer works.');
      pushToast('success', 'Invite code rotated. The old code no longer works.');
    } catch (error) {
      if (isSessionExpiredError(error)) return;
      setRotateError(describeActionError(error, "Couldn't rotate the invite code. Try again."));
    } finally {
      setRotating(false);
    }
  }

  if (!code) {
    return (
      <Alert tone="info" icon="lock">
        <p>An invite code isn’t available for your role in this community.</p>
      </Alert>
    );
  }

  return (
    <div className="invites-tab">
      <CopyField
        label="Community invite code"
        value={code}
        displayValue={groupCode(code)}
        helperText="Anyone with this code can join this community. Share it only with people you trust."
        inputRef={codeRef}
      />

      <div className="measure-rule" aria-hidden="true">
        <span className="measure-rule__segment" />
        <span className="measure-rule__line" />
      </div>

      <div className="invites-tab__rotate">
        <Button
          type="button"
          variant="danger-outline"
          size="md"
          iconLeft="rotate-cw"
          onClick={() => {
            setRotateError(null);
            setRotateOpen(true);
          }}
        >
          Rotate code
        </Button>
        <p className="invites-tab__hint">Rotating invalidates the current code immediately.</p>
      </div>

      <span className="visually-hidden" role="status" aria-live="polite" aria-atomic="true">
        {announcement}
      </span>

      <ConfirmDialog
        open={rotateOpen}
        title="Rotate invite code?"
        body="The current code will stop working immediately. People who already joined stay in the community."
        confirmLabel="Rotate code"
        loadingLabel="Rotating code…"
        icon="rotate-cw"
        busy={rotating}
        error={rotateError}
        onCancel={() => {
          if (rotating) return;
          setRotateOpen(false);
          setRotateError(null);
        }}
        onConfirm={() => void handleRotate()}
      />
    </div>
  );
}

// ===========================================================================
// Members tab
// ===========================================================================

type MemberConfirm =
  | { type: 'demote' | 'kick' | 'transfer'; member: CommunityMember }
  | null;

function MembersTab({
  community,
  currentUser,
  refreshCommunities,
  deleteCommunityAndSelect,
  leaveCommunity,
  pushToast,
  onClose,
  syncToken,
}: {
  community: Community;
  currentUser: PublicUser;
  refreshCommunities: () => Promise<void>;
  deleteCommunityAndSelect: (communityId: string) => Promise<{ name: string }>;
  leaveCommunity: (communityId: string) => Promise<{ name: string }>;
  pushToast: (tone: 'info' | 'success' | 'error', message: string) => void;
  onClose: () => void;
  /** Incremented by realtime ready/member events to refresh the list. */
  syncToken: number;
}) {
  const { status: realtimeStatus, browserOnline, onlineUserIds } = useRealtime();
  const [members, setMembers] = useState<CommunityMember[]>([]);
  const [status, setStatus] = useState<'loading' | 'ready' | 'error'>('loading');
  const [error, setError] = useState<unknown>(null);
  const [filter, setFilter] = useState('');
  const [actionAlert, setActionAlert] = useState<string | null>(null);

  const reqIdRef = useRef(0);
  const abortRef = useRef<AbortController | null>(null);
  const loadedRef = useRef(false);
  const loadedCommunityRef = useRef<string | null>(null);

  const loadMembers = useCallback(async (silent = false): Promise<void> => {
    const sameCommunity = loadedCommunityRef.current === community.id;
    if (!sameCommunity) {
      loadedCommunityRef.current = community.id;
      loadedRef.current = false;
      setMembers([]);
    }
    const silentMode = silent && sameCommunity && loadedRef.current;
    const reqId = ++reqIdRef.current;
    abortRef.current?.abort();
    const controller = new AbortController();
    abortRef.current = controller;
    if (!silentMode) {
      setStatus('loading');
      setError(null);
    }
    try {
      const list = await listMembers(community.id, controller.signal);
      if (reqId !== reqIdRef.current) return;
      loadedRef.current = true;
      setMembers(list);
      setStatus('ready');
    } catch (err) {
      if (reqId !== reqIdRef.current || isAbortError(err) || isSessionExpiredError(err)) return;
      if (silentMode) return;
      setError(err);
      setStatus('error');
    }
  }, [community.id]);

  useEffect(() => {
    void loadMembers(true);
    return () => {
      abortRef.current?.abort();
    };
  }, [loadMembers, syncToken]);

  const presenceFor = (userId: string): 'online' | 'offline' | 'unknown' => {
    if (!browserOnline || realtimeStatus !== 'connected') return 'unknown';
    return onlineUserIds.has(userId) ? 'online' : 'offline';
  };

  // Confirmations
  const [confirm, setConfirm] = useState<MemberConfirm>(null);
  const [confirmBusy, setConfirmBusy] = useState(false);
  const [confirmError, setConfirmError] = useState<string | null>(null);
  const [transferText, setTransferText] = useState('');

  // Delete community (owner)
  const [deleteOpen, setDeleteOpen] = useState(false);
  const [deleteText, setDeleteText] = useState('');
  const [deleteBusy, setDeleteBusy] = useState(false);
  const [deleteError, setDeleteError] = useState<string | null>(null);

  // Leave community (non-owner)
  const [leaveOpen, setLeaveOpen] = useState(false);
  const [leaveBusy, setLeaveBusy] = useState(false);
  const [leaveError, setLeaveError] = useState<string | null>(null);

  const username = confirm?.member.user.username ?? '';

  function openConfirm(action: MemberAction, member: CommunityMember): void {
    if (action === 'promote') {
      setActionAlert(null);
      void (async () => {
        try {
          const updated = await updateMemberRole(community.id, member.user.id, 'admin');
          setMembers((current) => current.map((item) => (item.user.id === updated.user.id ? updated : item)));
          pushToast('success', `@${member.user.username} is now an admin.`);
        } catch (err) {
          if (isSessionExpiredError(err)) return;
          setActionAlert(describeActionError(err, "Couldn't change that role. Try again."));
        }
      })();
      return;
    }
    setConfirmError(null);
    setTransferText('');
    setConfirm({ type: action, member });
  }

  async function handleConfirm(): Promise<void> {
    if (!confirm || confirmBusy) return;
    const target = confirm.member;
    const targetUsername = target.user.username;
    setConfirmBusy(true);
    setConfirmError(null);
    try {
      if (confirm.type === 'demote') {
        const updated = await updateMemberRole(community.id, target.user.id, 'member');
        setMembers((current) => current.map((item) => (item.user.id === updated.user.id ? updated : item)));
        setConfirm(null);
        pushToast('success', `@${targetUsername} is now a member.`);
      } else if (confirm.type === 'kick') {
        await removeMember(community.id, target.user.id);
        setMembers((current) => current.filter((item) => item.user.id !== target.user.id));
        setConfirm(null);
        pushToast('success', `Kicked @${targetUsername}.`);
      } else {
        await updateMemberRole(community.id, target.user.id, 'owner');
        setConfirm(null);
        pushToast('success', `Ownership transferred to @${targetUsername}. You’re now an admin.`);
        await Promise.allSettled([refreshCommunities(), loadMembers()]);
      }
    } catch (err) {
      if (isSessionExpiredError(err)) return;
      setConfirmError(describeActionError(err, "Couldn't complete that action. Try again."));
    } finally {
      setConfirmBusy(false);
    }
  }

  async function handleDelete(): Promise<void> {
    if (deleteBusy || deleteText !== community.name) return;
    setDeleteBusy(true);
    setDeleteError(null);
    try {
      await deleteCommunityAndSelect(community.id);
      setDeleteOpen(false);
      onClose();
    } catch (err) {
      if (isSessionExpiredError(err)) return;
      setDeleteError(describeActionError(err, "Couldn't delete the community. Try again."));
    } finally {
      setDeleteBusy(false);
    }
  }

  async function handleLeave(): Promise<void> {
    if (leaveBusy) return;
    setLeaveBusy(true);
    setLeaveError(null);
    try {
      await leaveCommunity(community.id);
      setLeaveOpen(false);
      onClose();
    } catch (err) {
      if (isSessionExpiredError(err)) return;
      setLeaveError(describeActionError(err, "Couldn't leave the community. Try again."));
    } finally {
      setLeaveBusy(false);
    }
  }

  const query = filter.trim().toLowerCase();
  const visible = query.length === 0
    ? members
    : members.filter(
        (member) =>
          member.user.display_name.toLowerCase().includes(query) ||
          member.user.username.toLowerCase().includes(query),
      );
  const groups: Array<{ role: CommunityMember['role']; label: string; items: CommunityMember[] }> = [
    { role: 'owner', label: 'Owner', items: visible.filter((member) => member.role === 'owner') },
    { role: 'admin', label: 'Admins', items: visible.filter((member) => member.role === 'admin') },
    { role: 'member', label: 'Members', items: visible.filter((member) => member.role === 'member') },
  ];

  const confirmOpen = confirm !== null;
  const confirmTitle =
    confirm?.type === 'demote'
      ? `Remove admin role from @${username}?`
      : confirm?.type === 'kick'
        ? `Kick @${username}?`
        : `Transfer ownership to @${username}?`;
  const confirmBody =
    confirm?.type === 'demote'
      ? `@${username} will become a regular member and lose access to community settings.`
      : confirm?.type === 'kick'
        ? `They'll be removed from ${community.name} and can only rejoin with a valid invite code.`
        : `@${username} will become the community owner. You'll become an admin and keep access to manage the community.`;
  const confirmLabel =
    confirm?.type === 'demote' ? 'Remove admin' : confirm?.type === 'kick' ? 'Kick' : 'Transfer ownership';
  const confirmLoading =
    confirm?.type === 'demote'
      ? 'Removing admin…'
      : confirm?.type === 'kick'
        ? 'Kicking…'
        : 'Transferring ownership…';
  const confirmIcon = confirm?.type === 'demote' ? 'shield' : confirm?.type === 'kick' ? 'door-open' : 'crown';

  return (
    <div className="members-tab">
      {actionAlert ? (
        <Alert tone="danger" icon="triangle-alert" role="alert">
          <p>{actionAlert}</p>
        </Alert>
      ) : null}

      <div className="members-toolbar">
        <p className="members-count type-overline">Members — {members.length}</p>
        <TextField
          label="Search members"
          name="member_search"
          value={filter}
          onChange={setFilter}
          placeholder="Name or @username"
          autoComplete="off"
          autoCapitalize="none"
          autoCorrect="off"
          spellCheck={false}
          className="members-search"
        />
      </div>

      {status === 'loading' ? (
        <div className="settings-skeleton" role="status" aria-live="polite">
          <span className="visually-hidden">Loading members…</span>
          {[0, 1, 2, 3].map((row) => (
            <div key={row} className="settings-skeleton__row" aria-hidden="true">
              <span className="skeleton skeleton--avatar" />
              <span className="skeleton" style={{ width: `${44 - row * 5}%`, height: 12 }} />
              <span className="skeleton" style={{ width: 64, height: 18 }} />
            </div>
          ))}
        </div>
      ) : null}

      {status === 'error' ? (
        <ErrorState
          {...describeLoadFailure(error, 'members')}
          onRetry={() => void loadMembers()}
          headingLevel={3}
        />
      ) : null}

      {status === 'ready' ? (
        <>
          {visible.length === 0 ? (
            <div className="settings-empty">
              <p className="settings-empty__title">No members found</p>
              <p className="settings-empty__body">Try a different name or username.</p>
            </div>
          ) : (
            <div className="member-groups">
              {groups.map((group) =>
                group.items.length === 0 ? null : (
                  <section key={group.role} className="member-group" aria-labelledby={`member-group-${group.role}`}>
                    <h3 id={`member-group-${group.role}`} className="member-group__title type-overline">
                      {group.label} · {String(group.items.length).padStart(2, '0')}
                    </h3>
                    <ul className="member-list">
                      {group.items.map((member) => (
                        <MemberRow
                          key={member.user.id}
                          member={member}
                          viewerRole={community.role}
                          isSelf={member.user.id === currentUser.id}
                          presence={presenceFor(member.user.id)}
                          onAction={openConfirm}
                        />
                      ))}
                    </ul>
                  </section>
                ),
              )}
            </div>
          )}

          {community.role === 'owner' ? (
            <section className="danger-zone" aria-labelledby="danger-zone-title">
              <h3 id="danger-zone-title" className="danger-zone__title type-overline">
                Danger zone
              </h3>
              <div className="danger-zone__row">
                <div className="danger-zone__copy">
                  <p className="danger-zone__label">Leave community</p>
                  <p className="danger-zone__helper">Owner cannot leave; transfer ownership or delete the community.</p>
                </div>
                <Button type="button" variant="secondary" size="md" iconLeft="door-open" disabled>
                  Leave community
                </Button>
              </div>
              <div className="danger-zone__row">
                <div className="danger-zone__copy">
                  <p className="danger-zone__label">Delete community</p>
                  <p className="danger-zone__helper">
                    Permanently deletes all channels, messages, and memberships. This can’t be undone.
                  </p>
                </div>
                <Button
                  type="button"
                  variant="danger-outline"
                  size="md"
                  iconLeft="trash-2"
                  onClick={() => {
                    setDeleteText('');
                    setDeleteError(null);
                    setDeleteOpen(true);
                  }}
                >
                  Delete community
                </Button>
              </div>
            </section>
          ) : (
            <section className="danger-zone danger-zone--leave" aria-labelledby="leave-zone-title">
              <h3 id="leave-zone-title" className="danger-zone__title type-overline">
                Leave community
              </h3>
              <div className="danger-zone__row">
                <div className="danger-zone__copy">
                  <p className="danger-zone__helper">You’ll need a new invite code to rejoin this community.</p>
                </div>
                <Button
                  type="button"
                  variant="danger-outline"
                  size="md"
                  iconLeft="door-open"
                  onClick={() => {
                    setLeaveError(null);
                    setLeaveOpen(true);
                  }}
                >
                  Leave community
                </Button>
              </div>
            </section>
          )}
        </>
      ) : null}

      <ConfirmDialog
        open={confirmOpen}
        title={confirmTitle}
        body={confirmBody}
        confirmLabel={confirmLabel}
        loadingLabel={confirmLoading}
        icon={confirmIcon}
        busy={confirmBusy}
        error={confirmError}
        confirmDisabled={confirm?.type === 'transfer' && transferText.trim() !== username}
        onCancel={() => {
          if (confirmBusy) return;
          setConfirm(null);
          setConfirmError(null);
        }}
        onConfirm={() => void handleConfirm()}
      >
        {confirm?.type === 'transfer' ? (
          <TextField
            label={`Type "${username}" to confirm`}
            name="transfer_confirm"
            value={transferText}
            onChange={setTransferText}
            helperText="This makes the target member the owner and you an admin."
            autoComplete="off"
            autoCapitalize="none"
            autoCorrect="off"
            spellCheck={false}
            readOnly={confirmBusy}
          />
        ) : null}
      </ConfirmDialog>

      <ConfirmDialog
        open={deleteOpen}
        title={`Delete ${community.name}?`}
        body="This permanently deletes all channels, messages, and memberships in this community. This can't be undone."
        confirmLabel="Delete community"
        loadingLabel="Deleting community…"
        icon="trash-2"
        busy={deleteBusy}
        error={deleteError}
        confirmDisabled={deleteText !== community.name}
        onCancel={() => {
          if (deleteBusy) return;
          setDeleteOpen(false);
          setDeleteError(null);
        }}
        onConfirm={() => void handleDelete()}
      >
        <TextField
          label={`Type "${community.name}" to confirm`}
          name="delete_confirm"
          value={deleteText}
          onChange={setDeleteText}
          autoComplete="off"
          autoCapitalize="none"
          autoCorrect="off"
          spellCheck={false}
          readOnly={deleteBusy}
        />
      </ConfirmDialog>

      <ConfirmDialog
        open={leaveOpen}
        title={`Leave ${community.name}?`}
        body="You'll need a new invite code to rejoin."
        confirmLabel="Leave community"
        loadingLabel="Leaving…"
        icon="door-open"
        busy={leaveBusy}
        error={leaveError}
        onCancel={() => {
          if (leaveBusy) return;
          setLeaveOpen(false);
          setLeaveError(null);
        }}
        onConfirm={() => void handleLeave()}
      />
    </div>
  );
}

// ===========================================================================
// Channels tab
// ===========================================================================

function ChannelsTab({ workspace }: { workspace: WorkspaceController }) {
  const [createOpen, setCreateOpen] = useState(false);
  const [editing, setEditing] = useState<Channel | null>(null);
  const [deleting, setDeleting] = useState<Channel | null>(null);
  const [deleteBusy, setDeleteBusy] = useState(false);
  const [deleteError, setDeleteError] = useState<string | null>(null);

  const channels = workspace.channels;
  const textChannels = channels.filter((channel) => channel.kind === 'text');
  const voiceChannels = channels.filter((channel) => channel.kind === 'voice');
  const indexOf = (channel: Channel): number => channels.findIndex((item) => item.id === channel.id) + 1;

  async function handleCreate(input: CreateChannelInput): Promise<Channel> {
    const created = await workspace.createChannelInSelected(input);
    const glyph = created.kind === 'text' ? '#' : '~';
    setCreateOpen(false);
    workspace.pushToast('success', `Created ${glyph}${created.name}.`);
    return created;
  }

  async function handleUpdate(channelId: string, patch: UpdateChannelPatch): Promise<Channel> {
    const updated = await workspace.updateChannelAndRefresh(channelId, patch);
    setEditing(null);
    workspace.pushToast('success', `Updated #${updated.name}.`);
    return updated;
  }

  async function handleDelete(): Promise<void> {
    if (!deleting || deleteBusy) return;
    setDeleteBusy(true);
    setDeleteError(null);
    try {
      await workspace.deleteChannelAndRefresh(deleting.id);
      setDeleting(null);
    } catch (error) {
      if (isSessionExpiredError(error)) return;
      setDeleteError(describeActionError(error, "Couldn't delete the channel. Try again."));
    } finally {
      setDeleteBusy(false);
    }
  }

  const deleteTitle = deleting
    ? deleting.kind === 'text'
      ? `Delete #${deleting.name}?`
      : `Delete ${deleting.name}?`
    : 'Delete channel?';
  const deleteBody = deleting
    ? deleting.kind === 'text'
      ? "All messages in this channel will be permanently deleted. This can't be undone."
      : "Anyone connected will be disconnected. This can't be undone."
    : '';

  return (
    <div className="channels-tab">
      <div className="channels-tab__toolbar">
        <p className="channels-tab__count type-overline">Channels — {channels.length}</p>
        <Button
          type="button"
          variant="primary"
          size="md"
          iconLeft="plus"
          onClick={() => setCreateOpen(true)}
        >
          Add channel
        </Button>
      </div>

      {workspace.channelsStatus === 'loading' || workspace.channelsStatus === 'idle' ? (
        <ChannelListSkeleton />
      ) : null}

      {workspace.channelsStatus === 'error' ? (
        <ErrorState
          {...describeLoadFailure(workspace.channelsError, 'channels')}
          onRetry={workspace.retryChannels}
          headingLevel={3}
        />
      ) : null}

      {workspace.channelsStatus === 'ready' && channels.length === 0 ? (
        <div className="settings-empty">
          <p className="settings-empty__title">No channels yet</p>
          <p className="settings-empty__body">Create a text or voice channel so your community can start talking.</p>
        </div>
      ) : null}

      {workspace.channelsStatus === 'ready' && channels.length > 0 ? (
        <div className="settings-channel-groups">
          {textChannels.length > 0 ? (
            <section className="settings-channel-group" aria-label="Text channels">
              <h3 className="settings-channel-group__title type-overline">Text channels · {String(textChannels.length).padStart(2, '0')}</h3>
              <ul className="settings-channel-list">
                {textChannels.map((channel) => (
                  <SettingsChannelRow
                    key={channel.id}
                    channel={channel}
                    index={indexOf(channel)}
                    onEdit={() => setEditing(channel)}
                    onDelete={() => {
                      setDeleteError(null);
                      setDeleting(channel);
                    }}
                  />
                ))}
              </ul>
            </section>
          ) : null}
          {voiceChannels.length > 0 ? (
            <section className="settings-channel-group" aria-label="Voice channels">
              <h3 className="settings-channel-group__title type-overline">Voice channels · {String(voiceChannels.length).padStart(2, '0')}</h3>
              <ul className="settings-channel-list">
                {voiceChannels.map((channel) => (
                  <SettingsChannelRow
                    key={channel.id}
                    channel={channel}
                    index={indexOf(channel)}
                    onEdit={() => setEditing(channel)}
                    onDelete={() => {
                      setDeleteError(null);
                      setDeleting(channel);
                    }}
                  />
                ))}
              </ul>
            </section>
          ) : null}
        </div>
      ) : null}

      <CreateChannelDialog
        open={createOpen}
        onClose={() => setCreateOpen(false)}
        onCreate={handleCreate}
        onCreated={() => undefined}
      />

      <EditChannelDialog
        open={editing !== null}
        channel={editing}
        onClose={() => setEditing(null)}
        onUpdate={handleUpdate}
        onUpdated={() => undefined}
      />

      <ConfirmDialog
        open={deleting !== null}
        title={deleteTitle}
        body={deleteBody}
        confirmLabel="Delete channel"
        loadingLabel="Deleting channel…"
        icon="trash-2"
        busy={deleteBusy}
        error={deleteError}
        onCancel={() => {
          if (deleteBusy) return;
          setDeleting(null);
          setDeleteError(null);
        }}
        onConfirm={() => void handleDelete()}
      />
    </div>
  );
}

function SettingsChannelRow({
  channel,
  index,
  onEdit,
  onDelete,
}: {
  channel: Channel;
  index: number;
  onEdit: () => void;
  onDelete: () => void;
}) {
  const pad = String(index).padStart(2, '0');
  const glyph = channel.kind === 'text' ? '#' : '~';
  return (
    <li className="settings-channel-row">
      <span className="settings-channel-row__index type-mono-sm" aria-hidden="true">
        {pad}
      </span>
      <span className="settings-channel-row__glyph" aria-hidden="true">
        {glyph}
      </span>
      <span className="settings-channel-row__name">{channel.name}</span>
      <span className="settings-channel-row__kind type-overline">{channel.kind === 'text' ? 'Text' : 'Voice'}</span>
      <Menu
        label={`Actions for ${glyph}${channel.name}`}
        align="end"
        items={[
          { id: 'edit', label: 'Edit channel', icon: 'pencil', onSelect: onEdit },
          {
            id: 'delete',
            label: 'Delete channel',
            icon: 'trash-2',
            tone: 'danger',
            separatorBefore: true,
            onSelect: onDelete,
          },
        ]}
        trigger={(triggerProps) => {
          const { ref, ...buttonProps } = triggerProps;
          return (
            <button
              ref={ref}
              {...buttonProps}
              type="button"
              className="icon-btn icon-btn--ghost icon-btn--sm settings-channel-row__menu"
              aria-label={`More actions for ${glyph}${channel.name}`}
              title={`More actions for ${glyph}${channel.name}`}
            >
              <Icon name="more-horizontal" size={16} />
            </button>
          );
        }}
      />
    </li>
  );
}
