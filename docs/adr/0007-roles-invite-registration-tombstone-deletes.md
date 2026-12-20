# ADR-0007: Community Roles, Invite-Only Registration, and Tombstone Deletes

- **Status:** Accepted
- **Date:** 2026-12-20

## Context

Vimto is a private platform for a friend group. Three policy questions shape the data model and authorization code:

1. **Who can do what inside a community?** The model must be easy to reason about, easy to test, and sufficient for moderation by trusted friends.
2. **Who can join the platform and a community?** Open registration invites spam and unwanted accounts; community invite links must be revocable.
3. **What happens when a message is deleted?** Hard deletes remove rows that pagination, read markers, and clients may still reference, and they leave no trace, which complicates moderation and synchronization. Keeping content forever after a user deletes it is also undesirable.

## Decision

### Roles and permissions

- Community roles are exactly **`owner`**, **`admin`**, **`member`**. There are **no per-channel permission overrides** in v1.
- Permission matrix:
  - **Members** (and admins/owners): send messages, join voice channels.
  - **Owner and admin:** manage channels (create/update/delete), invite/kick members, rotate the community invite code.
  - **Owner only:** delete the community, transfer ownership.
- **DMs and 1:1 calls** require an **accepted friendship** and **no block** between the users; a blocked user's call attempt is rejected with 403.
- Messages: only the author or a community admin/owner may edit or delete; non-members cannot read or post.

### Invite-only registration

- Platform registration requires a server-side registration code configured via `VIMTO_REGISTRATION_CODE` (Phase 1; not part of the Phase 0 `.env.example`).
- Communities are joined via a unique `communities.invite_code`, which owner/admin can rotate; the old code stops working immediately.

### Message deletion

- Deletion is a **tombstone**: set `messages.deleted_at` (do not remove the row). Deleted content is not served to clients; clients render "message deleted".
- Editing sets `edited_at`. Message content is limited to 4000 characters. Messages are ordered and paginated by UUIDv7 `id` within `(channel_id, id DESC)`.
- `channel_reads.last_read_message_id` keeps working across tombstones because the message row remains.

## Consequences

### Positive

- Three roles and a small matrix are quick to implement, explain, and exhaustively test (Phase 2 permission tests).
- Invite codes keep both the platform and individual communities private; rotating a community code is an immediate revocation mechanism for leaked links.
- Tombstones keep message ordering, pagination, and read state coherent, and let clients converge on a consistent view after reconnect.
- No per-channel override tables or resolution logic in v1.

### Negative

- A single shared `VIMTO_REGISTRATION_CODE` is coarse: revoking one person's access means rotating the code for everyone; there is no per-invite tracking in v1.
- Owner/admin/member is inflexible for nuanced moderation needs; per-channel overrides or custom roles would need a new ADR and schema work.
- Tombstones keep rows forever, and deleted content must be scrubbed/omitted from all API and WS responses (a leak would expose "deleted" text).
- Transferring ownership and leaving/kicking edge cases (e.g., owner leaving) require careful rules in Phase 2.

### Follow-ups

- Phase 1: add `VIMTO_REGISTRATION_CODE` to `.env.example` (placeholder) and `.env` locally; never commit real values.
- Phase 2: write permission tests covering every role/route combination and old-invite-code rejection after rotation.
- Phase 4: tests that deleted messages never expose content via REST or WS, and that pagination still pages cleanly across tombstones.
- Deferred beyond v1: multi-use/expiring community invites (`community_invites`), reactions, finer-grained roles/per-channel overrides.
