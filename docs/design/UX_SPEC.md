# Vimto UX Specification

**Status:** Phase 0 design baseline — visual identity revised to **Cordial Press** (signature story + motif specs in `BRAND.md`)  
**Product:** Vimto — "Private communication, without the bloat."  
**Clients in scope:** Windows PC (Tauri 2 desktop) and Android phone (Tauri 2 mobile), sharing one React + TypeScript UI.  
**Companion documents:** `docs/design/BRAND.md` (Cordial Press concept, Drop/Measure/Seal motif geometry, research and voice), `docs/design/DESIGN_TOKENS.md` (visual direction, anti-slop guardrails, tokens), `docs/design/COMPONENTS.md`, `docs/design/WIREFRAMES.md`.

This document defines behavior, structure, copy, and accessibility. Visual values and the "Cordial Press" direction live in `BRAND.md` and `DESIGN_TOKENS.md` (§0 guardrails, palette, type, motion); component APIs and states live in `COMPONENTS.md`; ASCII layouts live in `WIREFRAMES.md`. Flows, information architecture, layouts, and microcopy below are unchanged by the visual revision; Phase 1 behavior shipped in `apps/desktop` is marked where relevant, with the Cordial Press visual restyle as the frontend target.

---

## 1. Product principles

| Principle | What it means in the product | Practical rule |
|---|---|---|
| **Private by default** | Identity is invite-gated; communities are join-by-code; presence is deliberately small. | Registration requires a valid registration code. No public directory, discoverability, or "people you may know". Only exact usernames can receive friend requests. |
| **Low-noise** | The UI should feel calm even when several conversations are active. | No read receipts, no reaction leaderboards, no promotional surfaces, no badge counts unless they change what the user should do next. Unread counts exist only for channels, pending requests, and the Friends tab. |
| **Explicit media consent** | The microphone and camera are never activated as a side effect of opening the app, opening a community, or clicking a channel. | Joining voice or starting/accepting a call is always a deliberate action on a labelled button. The OS permission prompt is requested only after that action. Mute/deafen are local UI states and are never broadcast as presence. |
| **Desktop + Android parity** | Every feature is reachable on both clients with equivalent meaning, not identical layouts. | Desktop uses hover and keyboard; Android uses touch, long-press, bottom sheets, and the system Back gesture. No feature is hover-only, and no feature is touch-only. |
| **One voice, one vocabulary** | Buttons, dialogs, and empty states use the same words everywhere. | See the terminology table in §6.2. "Community" is the user-facing word for a server. Voice channels are joined and disconnected; calls are accepted and ended. |
| **Accessible by construction (WCAG 2.2 AA)** | Accessibility is part of each component and flow, not a later audit. | Visible focus, 44 px touch targets on Android, 4.5:1 text contrast, never color alone for status, reduced-motion support, and keyboard-complete desktop flows. |
| **Honest about state** | The interface never pretends something succeeded or is live when it is not. | Loading, sending, reconnecting, offline, and denied-permission states have explicit copy. Tombstones replace deleted messages rather than silently removing them. |
| **Pressed, not templated** | The UI should look like a small private press made it for this group — recognisable before you read the name. | **Cordial Press**: one recurring Cordial Drop (the tittle in the "i", unread mark, seal, app icon), physical stamp controls (1.5 px ink outline + hard offset print shadow + 90 ms press), numbered ledger indices, ruled paper slips and poster-style auth — warm ink/oat neutrals with one carmine Cordial red. Standard controls stay conventional; no cool synthetic gradients, glow, glass blur, emoji icons, pill-everything or random decoration. Destructive and primary actions differ by treatment, icon and verb as well as colour. See `BRAND.md` and `DESIGN_TOKENS.md` §0. |

### 1.1 Brand and signature direction — Cordial Press

**Concept:** *Cordial Press — a private cellar, set in ink; one drop, pressed by hand.* Vimto is a cordial (a concentrate shared with friends), and the UI is a small hand-set press for that private cellar: printed slips and posters, numbered ledger entries, stamped buttons, ruled fields, and one recurring **Cordial Drop**. Press means the fruit press, the printing press, and the thumb press on a button. Full story, motif SVG paths, voice notes and research references are in **`BRAND.md`**.

**The five signature moves**

1. **The drop is the tittle.** The wordmark reads `Vımto` in Fraunces with a solid **CordialDrop** tittle over the dotless `ı`. The same Drop is the unread/new marker, the registration-code prefix, the centre of the **CordialSeal** in Splash and empty states, and the app-icon glyph. One shape, one family of meanings — never a presence dot, bullet or error mark.
2. **Every action is a stamp.** Buttons are rectangular (4 px radius) with a 1.5 px ink outline and a hard offset print shadow (3 px 3 px 0, zero blur). Hover lifts −1 px / shadow 4 px (fine pointers only); press moves +2 px and collapses the shadow in 90 ms. Focus remains a separate 2 px, 2 px-offset high-contrast ring. Disabled stamps lose shadow/outline.
3. **The interface is numbered like a ledger.** Azeret Mono indices orient real sequences: community plates `01`, channels `01 # general` / `02 ~ lounge`, sequential form fields `01 — Username` / `02 — Password`, and the placeholder rows `01 Communities / 02 Messaging / 03 Voice`. Indices that duplicate adjacent labels are `aria-hidden`.
4. **Ledger messages, not bubble chat.** Messages are margin-and-body rows on a clean surface: mono timestamp in the left margin (desktop), monogram avatar + author + stamp role badge on a group's first line, plain 16 px body text aligned to one column, a ruled date divider, a Drop-led `NEW` rule, and a struck-row tombstone. Hover/focus (desktop) or long-press/More (Android) actions are stamp buttons. The composer is an index-card slip (`TO: #general`, mono counter, rectangular Send stamp).
5. **Auth and empty moments are printed matter.** Desktop auth is a two-leaf paste-up: a ruled **poster** (huge stacked Fraunces tagline, oversized Drop watermark, measure-grid and folio) and an overlapping **invitation slip** (numbered overline, Drop seal, numbered ruled fields, a Drop-stamped monospace registration-code box, stamp primary button). Splash is a seal + wordmark + Measure loader. Empty states use the seal and a one-word folio before the Fraunces heading.

**Palette & material:** cordial red (`#B02042` dark / `#941634` light), Cordial Drop (`#EE9EAE` dark / `#941634` light), warm ink/oat paper and one functional honey for warning/in-voice/the Measure; teal = in-call/info, green = online/success, vermilion = destructive/error only. Dark-first; light is the morning proof. Paper-grain is forbidden; only a deterministic CSS **measure grid** (32 px rules + one vertical Cordial margin) on poster/backdrop surfaces. No blur shadows, glass, glow, gradients, emoji icons or rotated stickers.

**Type:** UI reading text and every message/form/button stay in Segoe UI Variable (Windows) / Roboto (Android) at 14 px minimum (messages 16/24). **Fraunces** (bundled OFL 1.1, 118 KB) sets the wordmark, auth poster, community/channel mastheads, `You're in` and page empty-state headings. **Azeret Mono** (one new bundled OFL 1.1 variable font, 25.6 KB Latin WOFF2) sets overlines, indices, margin timestamps, counts, invite codes and hints — never paragraphs or message bodies.

**Motif placement map (what appears where)**

| Surface | Drop | Measure (5 ticks) | Seal / folio | Numbering (Azeret Mono) |
|---|---|---|---|---|
| Splash / restore | Seal centre + wordmark tittle | Loader (replaces spinner) | Seal md + footer folio | `RESTORING YOUR SESSION` |
| Auth poster / masthead | Wordmark tittle + watermark | Poster footer end mark (optional) | Watermark; folio `PRIVATE CORDIAL · SMALL CIRCLE · EST. 2026` | `INVITATION No. 01` overline |
| Invitation slip | Tittle; slip overline lead; code-box prefix | Optional footer micro mark | Small overline stamp `RETURNING MEMBER` / `NEW MEMBER` | Field indices `01`–`04`; switch line plain |
| Authenticated shell masthead | Wordmark tittle; avatar monogram fill | — | — | `@username` mono, server line, colophon |
| `You're in` leaf | Watermark top-right (decorative) | — | Optional seal-md stamp | Row indices `01/02/03`; `COMING LATER` stamp badges |
| Profile slip | Monogram avatar fill; success band without Drop | — | — | `PROFILE · 01`, bio `n / 280`, field indices optional |
| Community rail / sidebar (future) | Unread Drop on community plate/channel row | — | — | Plate `01`, channel `01 # general` |
| Messages (future) | `NEW` rule lead; typing drops | Typing = 3 drops, not Measure | — | Margin timestamps `10:02`, date `21 DEC 2026`, edited marker |
| Voice / calls (future) | — (never honey/recolor Drop) | Speaking meter in tiles/ON AIR strip; active ticks honey | — | `ON AIR`, participant count, call timer |
| Empty states | Seal centre Drop | Seal ticks on md/lg | `CordialSeal` + folio `PLATE 01` | Folio is mono overline; no fake counts |

The authoritative values, font/icon specs, contrast pairs and component tokens are in `DESIGN_TOKENS.md`; the brand rationale, motif SVG geometry and research notes are in `BRAND.md`. Flows, naming and normative copy in this document are unchanged by the signature system.

### 1.2 Implementation status — Phase 1 baseline (shipped)

`apps/desktop` implements the Phase 1 auth slice and an authenticated placeholder shell (behavior below). **Cordial Press** is the signature visual system the frontend is to apply to those Phase 1 screens and icons; the rest of this document describes target behavior for later phases.

- **Auth screens (A1–A3) — behavior shipped, Cordial Press restyle target:** Splash/restore, restore-failed, Login, and Register are implemented; Login/Register swap in place; labels and validation follow F-01/F-02 (including case-insensitive registration codes, 3–32 `[a-z0-9_.]` usernames, 8–128 passwords, and 201 → immediate automatic sign-in with Login fallback). The Cordial Press presentation replaces the current centered card with the poster + ruled invitation slip / Splash seal composition specified in A1–A3, `BRAND.md` and `DESIGN_TOKENS.md`.
- **Placeholder authenticated shell — behavior shipped, Cordial Press restyle target:** a masthead header (Cordial Press: Drop-tittle wordmark left; right-side user block with avatar — profile image URL or generated monogram on Cordial fill — display name, `@username` in Azeret Mono, and a direct tonal-vermilion **Sign out** stamp with LogOut icon and no confirmation dialog in Phase 1). Main is the Cordial Press two-leaf spread: a **"You're in" membership leaf** (numbered rows `01 Communities`, `02 Messaging`, `03 Voice`, each with a rectangular stamp badge `Coming later` — copy "Your account is ready, {display name}. Communities, text channels, and voice are arriving in later phases — there is nothing to join or send yet.") and a **compact Profile slip**. Footer colophon line: `Server: checking…` / `Server: connected` + app name/version / `Server: unreachable` + **Retry**. Browser preview shows the memory-only session note.
- **Compact Profile editor (current baseline for M6 Profile):** Display name (required, 1–64, helper "The name shown in chats."), Bio (optional, ≤280, helper "Optional. A short note about you.", placeholder "Tell people a little about yourself.", counter always shown as `{n} / 280`), Avatar URL (optional, ≤512, full `http://` or `https://` image URL, helper "Optional. A direct image link (http or https, up to 512 characters).", placeholder `https://…`). **Save changes** is disabled until the form is dirty and valid (loading label "Saving changes…"); the client PATCHes only changed fields and sends explicit `null` when Bio or Avatar URL is cleared; **Discard changes** restores server values; success shows an inline `role="status"` alert "Profile updated."; errors show inline alerts (offline: "You're offline. Reconnect to save your profile."; fallback: "Couldn't save your profile. Try again."). The header helper reads "Signed in as @{username}. Usernames can't be changed in this release." There is **no avatar color picker**; an invalid/failed image URL falls back to the generated monogram.
- **Not yet implemented (design targets):** communities, channel rail/sidebar, messaging, Friends, voice/calls, community settings, the full Settings dialog with Account / Voice & video / Notifications tabs, confirmation dialogs (including Settings → Account sign-out confirmation), and their empty/loading/offline states. Frames 3–10 except the Phase 1 shell elements and M1–M7 future sections are forward designs, not claims about current code.

---

## 2. Information architecture

### 2.1 Sitemap

```text
Vimto
├── Bootstrap
│   ├── Restoring session (valid stored session)
│   ├── Session expired -> Login
│   └── First run / signed out -> Auth
├── Auth
│   ├── Login
│   └── Register (requires registration invite code)
└── Main app shell
    ├── Communities
    │   ├── Channel list (text + voice groups)
    │   ├── Text channel view (messages + composer)
    │   ├── Voice channel view (participants + Join voice / connected controls)
    │   ├── Join community dialog (invite code)
    │   └── Community settings (Invites / Members / Channels; owner-only delete)
    ├── Friends
    │   ├── Friends list (All / Online)
    │   ├── Pending requests (incoming + outgoing)
    │   ├── Blocked users
    │   ├── Add friend (username)
    │   └── User profile (view, call, block, add friend)
    ├── You
    │   ├── Profile edit
    │   ├── Account
    │   ├── Voice & video (device settings placeholders)
    │   └── Notifications & sounds (placeholders)
    ├── Persistent voice control bar / mobile mini-bar + expanded sheet (while connected to a voice channel)
    └── Call overlay (incoming ring, outgoing ring, active 1:1 voice/video call)
```

### 2.2 App shell regions

| Region | Desktop (≥1024 px) | Compact desktop (768–1023 px) | Android (<768 px) |
|---|---|---|---|
| **Community rail** | Fixed 72 px left column: Friends, communities, Join community (+), You/Settings. | Fixed 64 px column; sidebar collapses into a drawer. | Reached through the Communities tab's community switcher sheet. |
| **Channel / Friends sidebar** | 240 px: community name + menu, channels or Friends sections, user panel at bottom. | 240 px collapsible drawer, toggled from the content header. | Not persistent; channel list is the root Communities tab screen. |
| **Content area** | Flexible; text channel, voice channel, Friends, or an empty-selection state. | Flexible; fills remaining width. | Single pane; pushed screens replace the previous screen. |
| **Member list** | Optional 240 px right column. Default open at ≥1280 px, closed at 1024–1279 px, toggled from the content header. | Not docked; opens as an overlay drawer (280 px) from the content header. | Opened from the channel header as a full-height panel or sheet. |
| **Voice status bar** | 64 px bar docked at the bottom of the content area while connected; remains visible while browsing other channels. | Same; spans remaining content width. | 56 px mini-bar docked above the tab bar (or above the bottom safe area on pushed screens); tap opens the expanded bottom sheet. |
| **Connection banner** | Top of the content area, below the content header. | Same. | Top of the current screen, below the safe-area inset. |

### 2.3 View model rules

- The **selected community**, **selected channel**, and **open pane** are client state. The last selected community is persisted per user; when possible the last selected channel is also persisted.
- **Friends** is a peer of communities in primary navigation, not a channel inside a community. Selecting Friends replaces the channel sidebar with Friends navigation on desktop and replaces the content screen on Android.
- **Settings/Profile** ("You") opens from the desktop user panel or rail. On Android it is the third bottom tab.
- A **profile view** is an overlay (dialog on desktop, sheet/full-screen push on Android) reachable from friends, member lists, and message authors.
- **Community settings** is reached only from the community header menu. It is a dialog on desktop and a pushed full screen on Android.
- **Voice connection is independent of the current view.** Once connected, the user can browse text channels, Friends, and settings while staying in voice. The voice control bar is the persistent proof of connection.
- **A 1:1 call is app-modal.** The call overlay covers the shell until the call ends, declines, times out, or fails.

---

## 3. User flows

Notation: every flow lists the path, numbered behavior, and state handling. Copy shown in `"quotes"` is normative and matches §6.

### F-01 First run: register with an invite code → automatic sign-in (Login fallback)

**Entry:** first launch, or the Login switch link "New to Vimto? Create an account with a registration code."  
**Goal:** create an account without a public sign-up path and enter the app through an immediate automatic sign-in; Login remains the fallback if that automatic sign-in fails.

1. App boot checks for a stored session. None exists → Login screen opens with the switch line "New to Vimto?" and the button/link "Create an account with a registration code."
2. User activates **Create an account with a registration code.** Register screen opens (desktop: Cordial Press poster + invitation slip paste-up; Android: compact masthead + scrolling slip). Initial focus is Registration code on desktop and the slip heading on touch viewports.
3. Form fields, in order:
   - **Registration code** — text input, required. Helper: "Ask the person who invited you for a code." Codes are **case-insensitive** (the server trims and compares case-insensitively); the input displays uppercase while typing (`text-transform: uppercase` plus `autoCapitalize="characters"`) in monospace with `autoComplete="off"`, `autoCorrect="off"`, and `spellCheck={false}`. Uppercase is display convenience only — lowercase input is accepted. The client trims whitespace and checks non-empty locally; it never decides validity.
   - **Username** — required, 3–32 characters matching `[a-z0-9_.]`; input is lowercased as the user types. Helper: "3–32 characters. Lowercase letters, numbers, periods, and underscores. This is how friends find you."
   - **Display name** — required, 1–64 characters. Helper: "The name shown in chats. You can change it later."
   - **Password** — required, 8–128 characters, not trimmed, masked with a show/hide icon button; helper: "At least 8 characters. Up to 128."
4. Client validates on blur and on submit. Errors appear under the field with `aria-describedby`; focus moves to the first invalid field.
5. User activates **Create account**. Button enters loading state with label "Creating account…" and is disabled; all fields become read-only during the request.
6. **Account created (HTTP 201 `{ user }`):** the client keeps the password only in memory long enough to immediately call `POST /v1/auth/login` with the same normalized username and password. If automatic sign-in succeeds, the client stores the session as in F-02 and enters the app directly — no Login stop and no "Account created" notice. In Phase 1 this opens the placeholder authenticated shell; later phases continue with the F-02 bootstrap restore.
7. **Fallback — automatic sign-in fails after 201:** any partial session is cleared; the client switches to Login with the username prefilled and an inline success notice "Account created. Sign in to continue." On desktop initial focus lands on Password (heading on touch). The user then signs in through F-02.

| State | UI behavior / copy |
|---|---|
| Idle | CTA enabled only when required fields are non-empty; validation messages appear after blur or submit. |
| Invalid registration code (403) | Inline field error under Registration code: "That registration code isn't valid or has already been used." Form remains filled; focus returns to Registration code. |
| Username taken (409) | Inline field error under Username: "That username is already taken. Try another." plus follow-up "Already yours? Log in instead" — a text button that switches to Login with the normalized username prefilled. |
| Invalid username | Inline errors: "Enter a username." / "Username must be 3–32 characters." / "Use only letters, numbers, periods, and underscores." |
| Invalid display name / password | Inline errors: "Enter a display name." / "Display name must be 64 characters or fewer." / "Enter a password." / "Password must be at least 8 characters." / "Password must be 128 characters or fewer." Never clear other fields. |
| Rate limited (429) | Form-level warning alert: "Too many attempts. Try again in {seconds} seconds." (or "in a moment" when no `Retry-After` is supplied). Submit disabled with a countdown until the window ends. |
| Offline | Form-level alert: "You're offline. Connect to the internet to create your account." Fields remain filled; submit can be retried. |
| Server error | Form-level alert: "Something went wrong on our side. Try again." Focus moves to the alert; fields remain filled. |
| Loading | Spinner inside button; "Creating account…". No duplicate submissions. |
| Created, auto sign-in succeeds | Enter the authenticated shell directly; session persisted per F-02. |
| Created, auto sign-in fails | Clear partial session; switch to Login with username prefilled and inline success notice "Account created. Sign in to continue."; focus Password on desktop (heading on touch). |

**Rules:** Registration codes are single-use, trimmed, case-insensitive, and validated only by the server. The client's uppercase display and trimming are input convenience, never a requirement for users to type uppercase, and never a local validity decision. The screen must not disclose whether an unused code exists independently of submitting the form.

---

### F-02 Login → last community restored

**Entry:** launch with no session, after sign-out/session expiry, or after the registration fallback (account created but automatic sign-in failed).

1. Login shows **Username**, **Password** (with show/hide), the primary **Sign in** button, and the switch line "New to Vimto?" with the button/link "Create an account with a registration code."
2. User submits. Button shows "Signing in…"; fields are read-only. Password is never logged or placed in URLs.
3. Client stores the returned session through the secure-store adapter and continues to the bootstrap step below (future phases) or to the Phase 1 placeholder shell. **Session storage:** in the Tauri app the refresh token is persisted in OS secure storage via the Rust `secure_store` commands (Windows Credential Manager; platform keychain/secure store elsewhere); in the non-Tauri browser dev preview it is kept in module memory only, is lost on page reload, and is never written to web storage. The browser preview shows a short note that the session ends on reload, and the signed-in shell shows the same note when the session is memory-only. Future phases fetch the bootstrap payload: own profile, communities, friends summary, presence, and pending-request count.
4. Client reads the persisted `lastCommunityId` for this user:
   - If that community still exists and the user is still a member, open it.
   - Otherwise, if the user belongs to at least one community, open the first community by server order.
   - Otherwise, open the **No communities** empty state inside the Communities tab.
5. Within the restored community, reopen the persisted last channel if it still exists and the user can access it; otherwise select the first text channel; if the community has no text channels, show the channel list with a "No channels yet" state.
6. Focus moves to the content heading (or the message region on desktop after a short delay) so keyboard and screen-reader users start in the content.
7. On Android, if the app was launched via a route that cannot be restored, fall back to the Communities tab.

| State | UI behavior / copy |
|---|---|
| Wrong credentials | Form-level alert: "Incorrect username or password." Focus returns to Password. Never reveal which field was wrong. |
| Missing fields | Inline errors: "Enter your username." / "Enter your password." |
| Rate limited | "Too many attempts. Try again in {seconds} seconds." Button disabled with countdown. |
| Offline | "You're offline. Connect to the internet to sign in." Keep the form filled; show offline banner. |
| Server unreachable | Form-level alert "Can't reach Vimto right now. Try again in a moment."; fields remain filled and submit can be retried. |
| Restore fails (community fetch error) | Shell opens in a safe empty state with an inline error panel "Couldn't load your communities." and **Retry**; do not silently sign the user out. |
| Stored session rejected (401/expired) | Navigate to Login with banner "Your session has expired. Sign in again." Clear stale tokens. |

---

### F-03 Join a community by invite code

**Entry points:** rail **+** button (desktop), community switcher → **Join with code** (Android), and the **No communities** empty state CTA.  
**Goal:** join an existing private community with a code supplied out of band.

1. **Join a community** dialog/sheet opens: title "Join a community", code input (auto-uppercase), helper "Enter the invite code you were given.", primary **Join**, secondary **Cancel**.
2. User types or pastes the code. Client trims whitespace, removes spaces, and uppercases.
3. User activates **Join** → button shows "Joining…"; input read-only.
4. **Success:** dialog closes; the new community appears in the rail / switcher and is selected; its channel list opens; toast "Joined {community name}." If the community has a default/first text channel it is opened; otherwise the channel-list empty state is shown.
5. **Failure:** error appears below the input; input remains editable and focused.

| State | UI behavior / copy |
|---|---|
| Empty input | **Join** disabled; helper remains. |
| Invalid / expired code | Inline error: "That invite code is invalid or has expired." |
| Already a member | Inline error: "You're already a member of this community." On dismiss, select the existing community. |
| Rate limited | "Too many attempts. Try again in {seconds} seconds." |
| Offline | "You're offline. Connect to the internet to join a community." |
| Loading | "Joining…"; Escape/back/cancel dismissed only after request settles or is safely aborted. |
| No communities after join | Channel list shows "No channels yet" with helper "An owner or admin hasn't created channels yet." |

If an owner rotates the invite code, old codes stop working immediately; users already in the community are unaffected. Join failures never distinguish "invalid" from "expired" (both use the same message).

---

### F-04 Send a message

**Entry:** a text channel is open and the user is online.

1. Composer sits at the bottom of the text channel, placeholder "Message #{channel}" (e.g. "Message #general"). It auto-grows up to 6 lines on desktop / 4 lines on Android, then scrolls internally.
2. User types. The **Send** button enables only when the trimmed value is non-empty and the connection is online. Character limit is 2,000; a counter appears at 1,800.
3. **Desktop:** `Enter` sends; `Shift+Enter` inserts a newline. **Android:** the keyboard Enter inserts a newline; the visible **Send** button sends. (Hardware keyboards follow desktop behavior when the composer is focused.)
4. On send, the draft clears immediately and an optimistic message bubble appears with the author avatar/name, timestamp, and a muted clock/"Sending" indicator. The composer keeps focus.
5. When the server acknowledges, the bubble becomes authoritative (server ID/timestamp), the pending indicator disappears, and the message list stays pinned to the bottom if it was within 80 px of the bottom.
6. **Failure:** the bubble shows an inline error state "Not sent" with **Retry** and **Remove** actions; the composer is not restored automatically. If the failure was caused by going offline, sending is disabled until reconnect (see F-10).
7. Drafts are preserved in memory per channel while switching channels during the session. Drafts are not persisted across app restarts in v1.

| State | UI behavior / copy |
|---|---|
| Empty / whitespace | Send disabled; Enter does nothing. |
| At limit | Counter "2,000 / 2,000"; further characters blocked; pasted overflow is trimmed and helper reads "Messages can be up to 2,000 characters." |
| Slow send (> 3 s) | Pending indicator changes to "Still sending…"; Cancel is not offered in v1. |
| Send rejected | Bubble error "Not sent" + **Retry** / **Remove**; toast "Message wasn't sent. Try again." |
| Offline | Composer and Send disabled; helper above composer: "You're offline. Reconnect to send messages." |
| Rate limited | Composer retains draft; alert "You're sending messages too quickly. Try again in {seconds} seconds." |
| Channel read-only / no permission | Composer replaced by "You don't have permission to send messages in this channel." (defensive state; v1 roles normally allow members to send). |

---

### F-05 Receive a live message

**Entry:** user is online; WebSocket delivers a `message.created` event for a channel they can access.

1. Client validates the event's channel membership and deduplicates by message ID (important after reconnects).
2. **If the channel is currently open:**
   - If the user is within 80 px of the bottom, append the message and keep the view pinned to the bottom.
   - If the user has scrolled up, append silently and show a floating **New messages ↓** button at the bottom of the message list; activating it scrolls to the newest message and hides the button.
   - A polite live region announces the new message when the user is on desktop with a screen reader and the message list has focus context; see §7.4.
3. **If the channel is not open:** increment that channel's unread count (cap display at "99+") and show a dot/count on the channel item; show an aggregate dot on the community rail item. On the open tab's title or Android tab? No OS badge in v1; only in-app indicators.
4. **Own messages** echoed from the server are reconciled with the optimistic bubble and never counted as unread.
5. **Tombstone events** (`message.deleted`) replace the message in place with the tombstone component; they do not change unread counts.
6. **Typing events** show the typing indicator only while the event is fresh (≤ 5 seconds); typing is ambient and never changes presence or unread state.

| State | UI behavior / copy |
|---|---|
| Unread count | Channel item badge "3", "99+"; accessible name includes "3 unread messages". |
| New messages while scrolled up | Floating "New messages" button with a down arrow. |
| Duplicate/out-of-order event | Ignored or ordered by server sequence/created timestamp; no visual flicker. |
| Event for unauthorized channel | Dropped silently. |
| Reconnect | Refetch the latest page for the open channel, reconcile optimistic/pending sends, then resume processing events. |

---

### F-06 Friend request → accept

**Entry:** Friends tab (Android) or Friends item in the rail (desktop).

1. **Send a request:** From Friends → **Add friend**, or Pending → **Add friend**. User enters an exact username and activates **Send request**.
   - Success: inline success panel "Request sent to @{username}." with **Done**; the outgoing request appears under Pending with a "Pending" badge and **Cancel request**.
   - Errors: "No Vimto user with that username." / "You can't add yourself." / "You're already friends with @{username}." / "You've already sent a request to @{username}." / "You can't send a request to this user." (blocked relationship; no further detail).
2. **Receive a request:** real-time event updates the Pending badge on Friends (and its tab/rail item) to the number of incoming requests. The recipient opens Friends → Pending and sees a **FriendRequestItem** with avatar, display name, `@username`, "Wants to be friends", and **Accept** / **Decline** buttons.
3. Recipient activates **Accept**. Button shows a busy state; on success the request row is removed, the user appears in the Friends list immediately (Online/Offline group), and both users get a toast/notification state: recipient "You and @{username} are now friends."; requester's list updates live and shows the new friend. If the requester is offline, the change is present on next launch.
4. Recipient activates **Decline**: row is removed optimistically with an undo-free confirm not required; toast "Request declined." The sender is not shown a decline notice; the outgoing request disappears from their Pending list the next time it syncs. No reason is ever requested.
5. **Cancel outgoing request:** removes the row after success; toast "Request canceled."
6. **Block:** From a friend row's overflow menu or a user profile, choose **Block**. Confirmation dialog: "Block @{username}? They won't be able to send you friend requests or call you. This also removes your friendship." Buttons **Cancel** / **Block**. On success, remove from Friends and Pending, add to Blocked, toast "Blocked @{username}." Blocked users cannot be called, request friends, or have pending requests. **Unblock** appears in Blocked with confirmation-free action + toast "Unblocked @{username}." Unblocking does not restore friendship.

| State | UI behavior / copy |
|---|---|
| Friends list empty | See §6.3. |
| Pending list empty | "No pending requests" / "Friend requests you send or receive will show up here." |
| Incoming request while viewing Pending | Row animates in without disturbing focus; screen reader announces "New friend request from {display name}." |
| Accept fails (user already blocked / request gone) | Row removed with toast "That request is no longer available." |
| Offline | Lists render from last known state read-only; Accept/Decline/Block/Add disabled with "You're offline. Reconnect to manage friends." |
| Same user accepts from another client | Real-time update reconciles both lists; no duplicate rows. |

---

### F-07 Join a voice channel

**Core consent rule:** opening a community, opening the Voice Channels group, or selecting a voice channel **never** requests microphone permission and **never** activates the microphone. Only activating the labelled **Join voice** CTA does.

1. User opens a community. The sidebar shows Text Channels and Voice Channels. Voice channel rows show a speaker icon and, if occupied, a participant count and stacked avatars/initials.
2. User selects a voice channel (e.g. `Lounge`). The content area shows the voice channel view: channel name, a short explanation "Join to talk. Your microphone is only used while you're connected.", participant tiles (or the empty state), and the primary CTA **Join voice**. If the user is already in another voice channel, the CTA reads **Switch here** and a caption says "You're connected to {current channel}."
3. User activates **Join voice**.
   - **First time on this device:** the OS/browser permission prompt for microphone access appears. The button enters a "Requesting microphone access…" state; a polite live region announces the same.
   - **If permission is already granted for this app session:** skip the prompt and go directly to "Connecting…".
4. **Allowed → connecting:** button/status shows "Connecting…"; a cancel option (**Cancel**) is available until connected. On success the voice control bar appears, the channel's participants update, and the user's presence changes to "In voice" for that channel. The mic becomes live. The user remains in the voice channel view by default.
5. **Denied or unavailable:** see the table below. The user is not connected and no retry loop runs automatically.
6. **Be in voice while browsing:** once connected, selecting a text channel (or Friends) does not disconnect voice. The voice control bar (desktop) or mini-bar (Android) stays visible with channel name, elapsed? No elapsed timer is shown for voice channels (timer reserved for 1:1 calls). The current channel's participant count updates live.
7. **Mute / Deafen (local only):**
   - **Mute** stops transmitting the microphone; the button label/tooltip becomes "Unmute" and the local UI shows "You are muted". Other participants see a muted icon next to the user's tile, which reflects the transmitted audio state but does **not** change the user's presence label (still "In voice").
   - **Deafen** stops receiving all remote audio and also mutes the microphone. While deafened, the mic control shows muted and is disabled; tooltip: "Undeafen to change your microphone." Turning deafen off restores the microphone's previous mute state.
   - Mute/deafen reset to unmuted when the user fully disconnects from voice or restarts the app. They are never persisted as presence.
8. **Switch channels:** while connected to `General`, selecting `Lounge` shows **Switch here**. Activating it keeps microphone permission, shows "Connecting…", leaves `General`, joins `Lounge`, and shows a toast "Switched to Lounge." The voice bar updates to the new channel. If the switch fails, the user returns to "Reconnecting…" for the original channel (or disconnected with an error if the original is gone).
9. **Leave voice:** activating **Disconnect** in the voice control bar ends audio capture immediately, removes the user from the channel, removes the voice bar, and shows a brief toast "Disconnected from {channel}." The button's accessible name is "Disconnect from {channel}"; the visible label is "Disconnect". **Leave** is reserved for leaving a community.

| State | UI behavior / copy |
|---|---|
| Viewing voice channel, not connected | CTA **Join voice**. No permission prompt has occurred. Participants visible with mute/speaking indicators. |
| Requesting permission | Button disabled, label "Requesting microphone access…". System prompt may cover the app. |
| Permission denied | Inline alert replacing the CTA area: "Microphone access is blocked. Allow microphone access in your device settings, then try again." Actions: **Try again**, **Learn how** (opens platform help text). On Android, if permanently denied, the primary action becomes **Open settings** (opens app settings) where available. |
| No microphone found | Alert: "We couldn't find a microphone. Connect one and try again." **Try again**. |
| Connecting | Button/status "Connecting…"; **Cancel** available. Cancel returns to disconnected state with copy "Voice connection canceled." |
| Connected | Voice bar visible. Tiles show speaking ring on active speaker. CTA in other channels reads **Switch here**. |
| Reconnecting | Voice bar status "Reconnecting voice…" with subtle progress; mic transmission paused; controls remain visible; **Disconnect** still works. Retry for up to 15 seconds, then show "Voice disconnected" alert with **Reconnect** and **Dismiss**. |
| Channel deleted/inaccessible while connected | Force disconnect; toast "This voice channel is no longer available." Return to channel list. |
| Other voice channel full/unavailable | Error beside CTA: "Couldn't join {channel}. Try again." |

**Presence rule:** while connected, the user is "In voice" only for other users' presence displays. Mute and deafen show as icons on participant tiles, not as a different presence state. A user can be "In voice" in exactly one channel at a time.

---

### F-08 One-to-one voice call

**Entry points:** phone icon on a friend row, on a friend's profile, or profile opened from a member list. Calls are available between friends only; the server enforces this.  
**Goal:** ring, accept/decline, and an explicit in-call overlay with mic mute and end call.

**Caller**
1. Caller activates **Call** (accessible name "Call {display name}") on a friend row/profile. The call overlay opens immediately in **outgoing ringing** state: friend's avatar, `@username`, "Calling {display name}…", status changes to "Ringing…" once the server confirms delivery, and a single **Cancel** button.
2. Microphone permission: if not already granted, the app requests it when calling starts. If denied: overlay closes (or shows) error "Microphone access is blocked. Allow microphone access in your device settings, then try again." Actions **Try again** / **Close**. No call is placed.
3. Ringing continues for **30 seconds**. If no answer: state "No answer", overlay auto-dismisses after 2 seconds (or immediately on **Close**).
4. If the callee declines: status "Call declined", auto-dismiss after 2 seconds / **Close**.
5. If callee is busy, offline, or unavailable: "Unavailable" / "@name is offline." Do not ring offline users. Auto-dismiss per above.
6. Callee accepts → active voice call (below).

**Callee**
1. Incoming call overlay appears over the entire app with the caller's avatar, display name, `@username`, "Incoming voice call", and two large buttons: **Decline** (danger secondary) and **Accept** (primary).
2. A looping ringtone plays (if sound enabled) and Android may use the in-app overlay + optional vibration; the overlay is the primary signal, not the sound.
3. **Accept** requests microphone permission if needed, then joins the call. If permission is denied, show the permission alert; the caller sees "Call declined" (not a silent hang). **Decline** ends ringing immediately and sends a decline.
4. The incoming ring times out after **30 seconds** with no answer: overlay dismisses and the caller sees "No answer". If the app is backgrounded, no push rings in v1; the incoming overlay is shown only while the app is open.

**Active voice call (both parties)**
1. Overlay shows a large remote tile (avatar/initials, display name, speaking ring when audio is detected), call state "Connected", an elapsed duration timer (mm:ss, starting at 00:01 when both are connected), and controls: **Mute microphone** (toggle), **End call** (danger, labelled "End call"). A camera button is not shown for voice calls.
2. The user is marked "In a call" for presence; no channel or counterpart name is disclosed to other users.
3. Ending or connection loss closes the overlay and returns to the previous screen, preserving scroll position.

| State | Exception / copy |
|---|---|
| Callee already in a call | Caller sees "Unavailable" and helper "@{name} is on another call." |
| Caller cancels before answer | Callee overlay dismisses; toast "Missed call from {display name}." |
| Ring tone failure | Overlay still appears; no blocking error. |
| Active call connection drops | Overlay status "Reconnecting call…" with **End call**; retry for up to 10 seconds, then "Call ended — connection lost." and dismiss. |
| Remote hangs up | Overlay status "{Name} ended the call." and auto-dismiss after 1.5 seconds. |
| Microphone muted | Button turns to "Unmute microphone"; local status label "You are muted"; remote tile shows muted icon. |

**Terminology:** **Accept**, **Decline**, **Cancel** (while outgoing), and **End call** (while active). "Leave" is never used for calls. Escape/Back does not end or decline a call in v1 (prevents accidental hang-ups); call controls are explicit buttons.

---

### F-09 One-to-one video call

Same ring/accept/decline/timeout flow as F-08, with these differences:

1. **Starting:** caller activates **Video call** (accessible name "Video call {display name}"). Starting a video call is the explicit consent action for microphone **and** camera; the app requests both permissions after the button press, not on app open.
2. **Permission handling:**
   - Microphone denied → as in F-08; call is not placed.
   - Camera denied or unavailable while microphone is allowed → show a non-blocking alert before/inside the call: "Camera access is blocked. You can continue with voice only, or allow camera access and try again." Actions **Continue voice only** / **Try again**. If the caller continues, the call proceeds as a video call UI with the local camera off; the callee sees the caller's avatar/initials tile.
3. **Incoming video call:** overlay copy "Incoming video call". **Accept** requests microphone and camera permissions (if not already granted). If camera is denied, the callee can still accept with **Continue voice only**; if microphone is denied, accept fails with the mic-permission alert and the caller sees "Call declined".
4. **Active video call overlay:**
   - Main area: remote video tile filling the overlay (letterboxed with `object-fit: cover`), with a functional neutral ink scrim behind the top header/bottom controls for legibility (no decorative or colored gradients). If the remote camera is off, the tile shows the remote avatar/initials on a dark neutral stage surface with copy "{Name}'s camera is off".
   - Local self-view inset (mirrored, ~120 px desktop / 96 px Android, top-right) shows the local camera or, if off, "Camera off" placeholder. Self-view is decorative for screen readers (`aria-hidden`), because the camera toggle conveys state.
   - Top/overlay header: remote display name, call state, elapsed timer.
   - Bottom control cluster: **Mute microphone** (toggle, `aria-pressed` = muted; shows "You are muted" status when muted), **Camera** (toggle, `aria-pressed` = camera on; shows "Camera off" status and a VideoOff slash when off; desktop tooltip describes the next action "Turn camera off" / "Turn camera on"), **End call** (solid vermilion danger button with PhoneOff icon + label, prominent). Mute/Camera controls use neutral stage surfaces (never vermilion); controls use ≥48 px targets on Android and 48–52 px on desktop.
   - Toggling camera off stops sending local video immediately and shows avatar/initials to the remote side. Turning it on may re-request permission if it was denied; a denial shows a toast "Camera access is blocked. Allow camera access in your device settings." and the toggle returns to off.
5. **Degradation:** if video fails but audio is healthy, audio continues and the remote tile shows "{Name}'s video is unavailable." If the whole call connection drops, follow F-08's reconnect rules.

---

### F-10 Offline and reconnecting behavior

**Goals:** never lose the user's orientation; never pretend a send succeeded; never leave stale live state on screen after reconnection.

| Connection state | Trigger | UI | Allowed actions |
|---|---|---|---|
| **Online** | Socket connected and bootstrap loaded. | No banner. | Everything in v1. |
| **Offline** | Network loss, socket closed, or OS reports no connectivity. | **ConnectionBanner** at top: "You're offline — messages will be available when you reconnect." with **Retry** (when a manual retry is meaningful). Banner uses warning styling and an offline icon. | Read cached shell data (communities, channels, last loaded messages, friends, own profile). Switch between cached channels. Voice/call follow their own rules below. |
| **Reconnecting** | A reconnect attempt is in progress after connectivity returns or backoff timer fires. | Banner changes to "Reconnecting…" with a subtle indeterminate progress indicator and no Retry button. | Read cached data only. |
| **Back online** | Socket reconnected, bootstrap resynced, subscriptions restored. | Banner disappears; toast "Back online." for 3 seconds. | All actions resume. |
| **Session expired** | Server rejects refresh/auth. | Modal dialog: "Your session has expired. Sign in again." with **Sign in**. | Only sign in. Local drafts are discarded after confirmation; no draft survives sign-out in v1. |

**Detailed behavior**

1. **Detection:** socket close begins a reconnecting state after a short grace period (avoid flashing the banner on transient blips under ~1.5 s). Explicit offline events show Offline immediately. Android app background/resume revalidates connectivity and refetches live state.
2. **Read-only mode while offline:**
   - Composer disabled with helper "You're offline. Reconnect to send messages."
   - Join voice, Switch here, call buttons, friend actions, invite management, channel management, and message delete are disabled. Helpers/tooltips: "You're offline. Reconnect to continue." or a context-specific variant from §6.4.
   - Cached presence must not look live: mark the presence area as stale with banner copy, and hide "Online" dots in favor of a neutral "Unknown while offline" styling? Simpler and less confusing: presence dots are dimmed and show a neutral hollow style while offline, with an accessible label "Presence unavailable while offline". This avoids showing friends as online when the data may be stale.
3. **Sending:** v1 has **no offline outbox**. A failed in-flight message remains as a "Not sent" bubble with **Retry** / **Remove**, available once back online. Pressing Retry re-submits with an idempotency key so reconnects cannot duplicate it.
4. **Reconnect sequence:** reconnect socket → resubscribe to current community/channel/friends/presence events → refetch open channel's latest messages and reconcile pending sends → refresh unread counts, voice participants, presence, and pending friend requests → render "Back online." toast. If refetch fails, show an inline error in the content area with **Retry** and keep the banner "Reconnecting…".
5. **Voice while offline/reconnecting:**
   - On network loss, voice bar shows "Reconnecting voice…", pauses mic transmission, keeps controls usable (Disconnect always works). Retries for up to 15 seconds.
   - If reconnected within 15 seconds, the user resumes in the same channel (mute/deafen states preserved) and the bar returns to normal.
   - After 15 seconds, leave the channel, remove the bar, and show alert/dialog "Voice disconnected. Check your connection and try again." with **Reconnect** (rejoins the last voice channel, requiring consent action again) and **Dismiss**. If the app is offline, **Reconnect** is disabled with helper "You're offline."
6. **Calls while offline/reconnecting:** active call overlay shows "Reconnecting call…" and remains on top with **End call**. If not restored within 10 seconds, the call ends ("Call ended — connection lost.") and the overlay dismisses. No automatic redial.
7. **App resume (Android/Windows):** on foreground, trigger an immediate connection check and refresh the current view; if the OS suspended the socket, show "Reconnecting…" briefly rather than stale "Online" state.
8. **Offline launch:** if a session exists but bootstrap data cannot be fetched and no cached shell exists, show a full-screen state: offline icon, "You're offline", "Messages will be available when you reconnect." + **Retry**; do not sign the user out. If cached shell exists, open it read-only with the offline banner.

---

## 4. Responsive layout rules

### 4.1 Breakpoints

| Name | Width | Primary devices | Shell behavior |
|---|---|---|---|
| **Mobile** | `< 768 px` | Android phones (portrait and most landscape) | Single pane with push/pop navigation, bottom tab bar, bottom sheets, mini voice bar. |
| **Compact desktop** | `768–1023 px` | Narrow Windows window; small tablets in landscape | Two/three panes with a collapsible sidebar; member list as overlay drawer; rail 64 px. |
| **Desktop** | `≥ 1024 px` | Windows PC default (target 1280×800+) | Full rail (72 px) + sidebar (240 px) + flexible content + optional member list (240 px). |

**Phone-landscape guard:** when `(pointer: coarse)` and viewport height `< 480 px`, use the mobile single-pane layout even if width is 768–1023 px. This keeps a phone in landscape from being treated as a small desktop.

**Windows window minimum:** compact layout is supported down to 768×600. Below 768 px the React UI falls back to the mobile layout; this is a graceful degradation, not a supported desktop target.

### 4.2 Desktop (≥1024 px)

- **Rail:** fixed 72 px; logo/wordmark area at top, **Friends** button, scrollable community icon list, **Join community (+)** button pinned near the bottom, **You** avatar/settings button at the bottom. Selected item has a left indicator bar (4×28 px, Cordial/brand token) and accessible `aria-current`.
- **Sidebar:** fixed 240 px; header (community name + settings/menu button) is 56 px; channel list scrolls; bottom user panel (avatar, display name `@username` truncated, presence text, settings gear) is 64 px. When Friends is selected, this pane becomes Friends navigation: All, Online, Pending (count), Blocked, Add friend.
- **Content header:** 56 px; shows current channel icon + name (`# general` or voice icon + `Lounge`), topic/purpose if present (truncated), member-list toggle, and (voice view) participant count. When Friends is active, header shows the active Friends subpage and actions.
- **Content body:** scrolls independently. Message list and voice participant grid scroll; composer stays fixed at the bottom of the text channel view. Channel-list empty selection shows a centered `EmptyState` with keyboard hints.
- **Member list:** optional 240 px, toggled from the content header. Grouped by role: Owner, Admins, Members; within groups ordered by presence (In call, In voice, Online, Offline) then display name. Hidden for Friends and settings views. Default open at ≥1280 px, closed at 1024–1279 px.
- **Voice bar:** 64 px, spans the content area from the sidebar's right edge to the window's right edge, docked above the bottom edge; overlays the bottom of the content with a top border and subtle elevated surface. Hidden when disconnected.
- **Overlay centering:** modals are centered with a 48 px minimum margin, trapped focus, and a scrim that blocks interaction with the shell. Menus/popovers overlay without resizing layout.
- **Scrolling:** rail, channel list, message list, member list, and settings panes each own their scroll. The window itself never scrolls vertically in the main shell.

### 4.3 Compact desktop (768–1023 px)

- Rail narrows to 64 px; all rail buttons remain 44×44 px, centered.
- The 240 px sidebar is a **collapsible pane**: open by default on launch, closed by the user; state persists for the window session. When closed, a **Menu** icon button in the content header opens it as a push-free column (content shrinks) or as an overlay drawer if the remaining content width would drop below 360 px. Content width never goes below 360 px.
- Member list is never docked. The header's member-list button opens a 280 px right-hand overlay drawer with its own close button and focus management.
- Voice bar spans from the rail's right edge (or sidebar's right edge if open) to the window edge and remains 64 px tall.
- Composer, modals, tooltips, and menus behave as in desktop; bottom-sheet behavior is not used.

### 4.4 Android mobile (<768 px)

- **Single pane + stack navigation.** Screens push from the right (reduced-motion: simple fade) and pop back. No split view.
- **Bottom tab bar:** 56 px tall + bottom safe-area inset, three tabs: **Communities**, **Friends**, **You**. Each tab has icon + text label; active tab uses brand accent and a clear state change (not color alone: filled icon + label weight). The tab bar is shown only on the three root tab screens and is hidden on pushed detail screens (chat, voice channel, settings subpages, community settings) to maximize reading space.
- **Communities tab (root):** header shows the current community avatar + name as a dropdown button that opens the **Your communities** bottom sheet (community list + **Join with code**). Below it is the channel list: Text Channels header, channel rows, Voice Channels header, voice channel rows with participant count/avatars. Tapping a text channel pushes Chat. Tapping a voice channel pushes Voice channel. If there are no communities, the tab shows the No communities empty state with **Join with code** and a hint that the community switcher also contains it.
- **Chat screen:** top app bar (56 px + top safe-area inset): **Back**, channel icon + `# name`, member-list icon, overflow menu. Message list scrolls beneath; composer is fixed above the keyboard and bottom inset.
- **Voice channel screen:** top app bar with **Back**, voice icon + name, participant count; scrolling participant tile grid; bottom action area with **Join voice** / **Switch here** (when disconnected) or status + **Disconnect** (when connected). Back while connected keeps voice running and shows the mini-bar.
- **Voice mini-bar + expanded sheet:** while in a voice channel, a 56 px mini-bar slides up at the bottom:
  - On root tab screens: docked directly above the tab bar.
  - On pushed screens (chat, voice channel, community settings): docked at the bottom above the gesture inset, replacing the position where the tab bar would sit.
  - Mini-bar contents: channel name + tiny live/speaking indicator, participant count, **Mute** icon button, **Disconnect** icon button; the left ~60% of the bar is a button that opens the expanded sheet (accessible label "Voice controls for {channel}"). Buttons are ≥44×44 px.
  - **Expanded bottom sheet:** scrim + panel sliding up from the bottom, max height 80% of viewport, drag handle, title `{channel}` / "Voice connected", participant tiles/list, large controls for **Mute**, **Deafen**, **Disconnect**, and a **View channel** link. Swipe down, scrim tap, Back, or Esc closes the sheet without disconnecting. Focus moves into the sheet and is trapped; on close, focus returns to the mini-bar.
- **TalkBack / screen reader order on pushed screens:** app bar (Back, title, actions) → content → bottom voice mini-bar (if present) → system nav.
- **Long-press:** message actions open a bottom sheet after ~500 ms press with visual press feedback; every message also exposes a visible **More actions** button so long-press is never the only way.
- **Hardware keyboard / larger screens (foldables, tablets):** at widths ≥768 px the compact/desktop layouts apply; touch targets stay ≥44 px even when desktop layout is used with touch input.

### 4.5 Touch targets, safe areas, and keyboard

- **Touch targets:** all interactive controls on Android are at least **44×44 CSS px**, with at least 8 px separation between adjacent targets. Visual icons may be 20–24 px inside larger hit areas. Dense desktop icon buttons are 32×32 px (minimum 32 px; 40×40 for primary controls).
- **Safe-area insets:** apply `env(safe-area-inset-top)` to app bars and auth screens, `env(safe-area-inset-bottom)` to the tab bar, mini-bar, bottom sheets, composer, and scroll padding, and left/right insets to landscape content. Background colors extend edge-to-edge behind system bars; interactive content never overlaps notches, cutouts, or gesture bars.
- **Viewport height:** use dynamic viewport units (`100dvh`) and the visible viewport when the keyboard is open. The composer and latest message must remain visible above the keyboard; fixed bottom bars hide while the soft keyboard is open except the composer itself.
- **Android Back behavior:**
  1. Close open menu/popover/tooltip.
  2. Close open dialog/bottom sheet (if it's a confirm dialog, Back = Cancel).
  3. Pop the current pushed screen.
  4. On a root tab, move the app to background (system default); if a community switcher sheet is open, step 2 already handled it.
  5. During an incoming or active call, Back is ignored; only explicit call buttons change call state. During outgoing ringing, Back cancels the call (same as **Cancel**).
  6. During voice connected with the expanded sheet closed, Back navigates away from the current screen but never disconnects voice.
- **Text input:** inputs use ≥16 px text on Android to avoid automatic zoom. Single-line inputs use the appropriate keyboard type (`text`, `password`, `url` not needed in v1). Autocorrect/spellcheck disabled for username and invite-code fields.
- **Orientation:** portrait is primary on Android. Landscape works in single-pane mode and keeps voice controls reachable; sheets still respect top/bottom insets.

---

## 5. Screen-by-screen inventory

Each screen lists purpose, key components, states, and any screen-specific copy not already covered in §3 or §6. Components are defined in `COMPONENTS.md`.

| ID | Screen | Purpose | Entry |
|---|---|---|---|
| A1 | Bootstrap / Splash | Restore session and route to Auth or Main. | App launch. |
| A2 | Login | Authenticate an existing account. | Signed out, session expired, registration auto-sign-in fallback. |
| A3 | Register | Create an account using a registration code (auto-signs in on 201; Login fallback). | Login → "Create an account with a registration code." |
| M1 | Communities / Channel list | Browse communities and channels; join with a code. | Communities tab (mobile), community selection (desktop). |
| M2 | Text channel | Read and send messages. | Channel selection. |
| M3 | Voice channel | See participants and join/switch/disconnect voice. | Voice channel selection. |
| M4 | Friends | Manage friends, requests, blocked users; start calls. | Friends tab (mobile), Friends rail item (desktop). |
| M5 | User profile | View a user's profile and act (call, friend, block). | Avatar/name in friends, messages, member list. |
| M6 | Settings / You | Edit profile, view account, see audio/video and notification placeholders. Phase 1 ships the compact Profile editor + footer health line in the placeholder shell; tabs and other sections remain future. | You tab (mobile), user panel/rail (desktop); Phase 1 shell card. |
| M7 | Community settings | Manage invite code, members/roles, channels; owner can delete community. | Community header menu → Community settings (owner/admin only). |
| O1 | Join community dialog | Enter a community invite code. | Rail +, switcher, empty state. |
| O2 | Call overlay | Ring and conduct 1:1 voice/video calls. | Friend row/profile call actions; incoming call event. |

### A1 — Bootstrap / Splash (Cordial Press)

- **Purpose:** avoid flashing Login when a valid session exists; make startup feel like opening a private press.
- **Layout:** full-viewport `--color-bg-canvas` with the subtle measure-grid pattern (`--pattern-ledger-line`; no pattern noise), centred column: `CordialSeal` md → wordmark (`Vımto`, Fraunces + CordialDrop tittle) → tagline "Private communication, without the bloat." in Fraunces `display-sm` → Azeret Mono status line `RESTORING YOUR SESSION` with `CordialMeasure` tick loader → footer folio `PRIVATE CORDIAL · SMALL CIRCLE` in muted overline. On mobile, seal sm/md, wordmark 32 px, same column with safe-area padding. The seal/Drop may play one 360 ms settle (opacity + 4 px Y); reduced motion shows it static.
- **Components:** `CordialSeal`, `Brand/Wordmark`, `CordialMeasure` loader, status text, folio.
- **States:**
  - Loading: Measure ticks sequence (static three-tick pattern under reduced motion); max 3 seconds before showing a stamped notice "Taking longer than expected…" with **Retry** (never stuck forever).
  - No session → Login (poster + invitation slip, A2).
  - Valid session → future Main shell (F-02); Phase 1 authenticated placeholder shell.
  - Session invalid → Login slip with expiry notice.
  - Offline with no cache → future offline full-screen state (§3 F-10 step 8), stamped slip styling.
- **Note for the implemented shell (Phase 1):** the backend health check at `GET /healthz` appears as a small, secondary **colophon** footer line in the authenticated shell: `Server: checking…` while probing, `Server: connected` plus app name/version when healthy, and `Server: unreachable` with a **Retry** stamp-ghost button when not. It uses Azeret Mono `mono-sm` with a status icon; never a primary CTA and never blocks Login/Register. The auth/splash screens do not block on health.

### A2 — Login (Cordial Press invitation slip)

- **Purpose:** sign in; first-run discovery of registration.
- **Layout:** **desktop ≥1024 px — two-leaf paste-up**, not a centered card: a max `1180px` grid with a left **poster leaf** (~58%) and a right **invitation slip** (432 px, overlapping the poster by 24 px, on `z-raised`). Poster: measure-grid backdrop, wordmark top-left, stacked Fraunces `poster` tagline "Private / communication, / without the / bloat.", oversized CordialDrop watermark bottom-right (decorative), footer colophon `PRIVATE CORDIAL · SMALL CIRCLE · EST. 2026`. Slip: `--slip-bg` (surface-2 dark / surface-1 light), 1.5 px ink outline, 4 px radius, 5 px 5 px hard print shadow, flat 4 px Cordial spine strip at the left edge; top overline `VIMTO CORDIAL Co. — INVITATION No. 01` with a 8 px Drop lead, small summary stamp `RETURNING MEMBER` top-right, Fraunces `display-sm` heading "Welcome back", UI subcopy "Sign in to your private corner of Vimto.", then numbered `01` Username and `02` Password ruled-line fields (mono index + UI label, 1.5 px bottom ink rule; Password has show/hide `IconButton` and 14 px helper), inline notice/form alerts, full-width **Sign in** Cordial stamp (`size="lg"` 48 px, 4 px radius, 1.5 px ink border, 3 px hard shadow, 90 ms press), and the switch line "New to Vimto?" + underlined button/link "Create an account with a registration code." No "Remember me".
  **Android <768 px:** single column — compact poster masthead (wordmark, Fraunces `display-sm` line "Private communication, / without the bloat.", small seal or Drop watermark, measure grid, ~160–190 px tall) above the slip (16 px side margins, 4 px radius, 3 px hard shadow, 18–20 px padding, starts within first viewport). Primary stamp 48 px full width; safe-area insets.
- **Key components:** `Brand/Wordmark` (wordmark with Drop tittle), `CordialDrop` watermark, `CordialSeal`/folio, invitation slip, numbered `TextField` ruled variant, Password reveal, stamp `Button` (primary), underlined switch link, inline `Alert` notice stamp, optional browser-preview note in Azeret Mono `mono-sm`.
- **States:** idle, field errors (rule thickens in vermilion + icon + message), submitting, wrong credentials, rate-limited countdown, offline, server unreachable, inline session-expired notice ("Your session has expired. Sign in again."), inline signed-out notice ("Signed out."), account-created fallback notice, browser-preview note ("Browser preview: sign-in works, but your session ends when you reload this page." shown only when not running under Tauri).
- **Copy:** heading "Welcome back"; subcopy "Sign in to your private corner of Vimto." (hidden on short desktop windows); labels **Username** / **Password** (with mono field indices `01`/`02`, `aria-hidden`); button "Sign in" / "Signing in…"; switch "New to Vimto?" → "Create an account with a registration code." There is no "Remember me" control and no "Log in" label. Initial focus: Username (Password when the username was prefilled, e.g. after the registration fallback) on desktop; slip heading on touch viewports.

### A3 — Register (Cordial Press invitation slip)

- **Purpose:** create an account only with a valid registration code.
- **Layout:** same poster + invitation slip composition as A2. Slip overline `INVITATION No. 01` with summary stamp `NEW MEMBER`; Fraunces heading "Create your account"; subcopy "Vimto is invite-only. You'll need a registration code to join." Fields in order: `01 — Registration code` (full **stamp box**: surface sunken, 1.5 px ink outline, 2 px 2 px hard shadow, 4 px radius, 16 px CordialDrop prefix, Azeret Mono value, uppercase display for convenience), `02 — Username`, `03 — Display name`, `04 — Password` (ruled-line fields; Password keeps show/hide). Duplicate-username state adds the follow-up "Already yours? Log in instead" under Username. Primary **Create account** Cordial stamp full width (`size="lg"`); switch line "Already have an account?" + underlined "Sign in".
- **States:** idle, validation errors, submitting, invalid code, username taken (with "Log in instead"), rate-limited countdown, offline, server error. On 201 the client signs in automatically with the same credentials and enters the app; only if that automatic sign-in fails does it transition to Login with the username prefilled, the notice "Account created. Sign in to continue.", and Password focused on desktop (heading on touch).
- **Copy:** subcopy under heading: "Vimto is invite-only. You'll need a registration code to join."; field helpers per F-01 ("Ask the person who invited you for a code."; "3–32 characters. Lowercase letters, numbers, periods, and underscores. This is how friends find you."; "The name shown in chats. You can change it later."; "At least 8 characters. Up to 128."); button "Create account" / "Creating account…"; switch "Already have an account?" → "Sign in". Registration codes are case-insensitive; uppercase input display is not a requirement. Field details/autocomplete attributes are listed in A3's earlier spec (Registration code: `autoComplete="off"`, `autoCapitalize="characters"`, `autoCorrect="off"`, `spellCheck={false}`, monospace; Username: lowercased, `autoComplete="username"`; Display name: `autoComplete="nickname"`; Password: `autoComplete="new-password"`).

### M1 — Communities / Channel list

- **Purpose:** switch communities, browse channels, enter channels, join another community.
- **Desktop/compact:** sidebar is the channel list; community rail handles switching. Content area shows a selected channel or the **Choose a channel** empty state. If a community has no channels, content shows "No channels yet".
- **Android Communities root:** community switcher header; list grouped as **Text Channels** and **Voice Channels**; channel rows show icon, name, unread state for text, participant count/avatars for voice; muted-style styling is not needed (no notification settings in v1).
- **Cordial Press shell (future):** the desktop rail is a numbered **spine** of community plates (`01`, `02` in Azeret Mono + monogram, hard print shadow on hover/active) with an 8 px Cordial Drop for unread; the 240 px sidebar becomes a ruled **channel index** — community masthead in Fraunces `headline`, measure-rule section overlines, rows `01 # general` / `02 ~ lounge` with mono indices, unread Drop + count stamp, and a flat selected tint with a 2 px Cordial edge marker. Android reuses the same numbering inside the Communities tab; unread counts remain numeric/accessible.
- **Key components:** `CommunityRailItem` (desktop), community switcher button, `ChannelListItem`, `Avatar` stack for voice, `EmptyState` (seal + folio), `ErrorState`, `ConnectionBanner`.
- **States:**
  - Loading: skeleton rows (6 channel rows + 2 headers).
  - Empty (no communities): "No communities yet" / "Have an invite code? Join a private community to start chatting." / **Join with code** / secondary "You can also find this under + in the community rail" (desktop: omit).
  - Empty community (no channels): "No channels yet" / "An owner or admin hasn't created channels yet. Check back soon."
  - Empty selection (desktop): "Pick a channel" / "Choose a text or voice channel from the sidebar, or open Friends to see who's around."
  - Error: `ErrorState` "We couldn't load this community." / **Try again**.
  - Offline: cached list read-only + connection banner; **Join with code** disabled.
  - Long content: channel list scrolls; community switcher sheet scrolls; long names truncate with ellipsis and expose full name via accessible name/title/log press "View full name"? Use two-line wrap in switcher sheet.
- **Unread/voice indicators:** unread is a small count/dot; voice counts show `2` next to a speaker icon and up to 3 overlapping avatars; accessible label e.g. "Lounge, voice channel, 2 people connected".

### M2 — Text channel

- **Purpose:** read history and exchange real-time messages.
- **Cordial Press message ledger (future, no bubble clones):** content masthead uses a 1.5 px bottom rule, Azeret Mono overline `CHANNEL 01 · TEXT` with `# general` set in Fraunces `headline`, topic in UI sans, member toggle and overflow as stamp IconButtons. Message rows have no bubbles or rounded fills: desktop uses a 56 px left margin for `mono-sm` timestamps, a 40 px outlined monogram stamp (Cordial fill or profile image), author in UI 600, optional role stamp badge, and 16/24 body aligned to one text column. Grouped messages omit avatar/name and keep the column; hover/focus reveals stamp action buttons (Copy, More) and a margin timestamp. The date divider is a 1 px rule with an Azeret mono label (`21 DEC 2026`), the unread divider is a 1 px rule led by a small Drop + `NEW`, tombstones are struck muted rows, and typing uses three small Drops in `--color-drop` + UI caption. The composer is an index-card slip (`TO: #general` mono overline, border-ink + hard shadow, optional Drop on focus) with a rectangular Send stamp, not a floating pill input.
- **Key components:** content header (`# name`, topic, member toggle, header menu), message list with `DateDivider`, `MessageItem`, `TypingIndicator`, tombstone states, "New messages" jump button, `MessageComposer`, `ConnectionBanner`, optional member list.
- **States:**
  - Loading history: skeleton bubbles (6 rows) with a subtle shimmer disabled under reduced motion; header already visible.
  - Empty channel: centered `EmptyState` at top of the message area: "This is the start of #{name}." / "Say hello — your first message will appear here." (text) — no composer disabled; composer remains active.
  - Loaded: messages grouped by author within 7 minutes and by day; date dividers at day boundaries.
  - Long history / pagination: oldest loaded message reached → "Beginning of #{name}"; loading older shows a top progress indicator; scroll anchoring keeps the viewport stable when older messages prepend.
  - New messages while scrolled up: floating "New messages" button with down arrow; unread divider "New" appears before first unread message when returning to a channel with unread messages.
  - Sending / failed: per-message pending and "Not sent" states.
  - Deleted: tombstone "This message was deleted." — elapsed time and slot preserved; no author actions; accessible name "Message deleted".
  - Offline: connection banner + composer disabled helper.
  - Error history: inline `ErrorState` "We couldn't load messages." / **Try again**; composer remains visible but disabled until loaded? Keep enabled if online so users can send? Safer: keep composer enabled; history error is independent.
  - Deleted while viewing: replaced in place; focus stays on the list; live region announces "Message deleted."
- **Header extras:** member list toggle; overflow menu with **Mute channel**? No notification settings in v1 — omit; **Copy channel name** not needed. Keep only member toggle and, for owner/admin, **Edit channel** accessible via Community settings; header menu can include "Community settings" for admins. Avoid nonfunctional actions.
- **Member list (when open):** grouped by role with presence labels; empty groups hidden.

### M3 — Voice channel

- **Purpose:** show who is in a voice channel and provide the explicit join/switch/disconnect controls.
- **Cordial Press voice language (future):** connected voice is an **ON AIR** broadcast strip, not a floating media card. The docked desktop `VoiceControlBar` is a full-width `surface-2` strip with a 1.5 px top ink rule, an Azeret Mono honey `ON AIR` overline + 8 px square tally, channel name in Fraunces `headline`, participant count in mono, Mute/Deafen as neutral stamp/ghost controls and **Disconnect** as a tonal danger-outline stamp (PhoneOff + label). Android's 56 px mini-bar is a stamped strip with the same tally/status and accessible icon buttons; the expanded sheet is a bottom sheet whose speaking rows use `CordialMeasure` five-tick honey meters (static three-tick pattern under reduced motion) next to participant names — never the brand Drop in honey. Labels stay plain: Join voice, Disconnect, Mute, Deafen. Member/participant counts and badges stay readable as numbers; no decorative animation when nobody is speaking.
- **Key components:** content header (voice icon + name, participant count, member toggle), pre-join explainer, `VoiceParticipantTile` responsive grid, primary CTA **Join voice** or **Switch here**, connected status panel, `VoiceControlBar` (desktop) / mini-bar + sheet (Android), `ConnectionBanner` when offline.
- **States:**
  - Empty, disconnected: no participants; `EmptyState` "No one's here yet" / "Join voice to start talking. Your microphone stays off until you join." / primary **Join voice**.
  - Occupied, disconnected: tiles for connected participants; CTA **Join voice** (or **Switch here** + caption when connected elsewhere).
  - Requesting permission / connecting / connected / denied / no mic / error / reconnecting: per F-07 table. In connected state a status row shows "Connected" with mic status "You are muted" when muted; the main CTA area is replaced by status + **Disconnect** (mini-bar/sheet also available on mobile; desktop voice bar is persistent).
  - Participant tile states: speaking (animated ring; static 2 px accent ring under reduced motion), muted (mic-off icon + label), deafened (headphone-off icon + label), "You" label, connection issue (subtle badge "Reconnecting").
  - Long content: tile grid scrolls within the content area; 2 columns on narrow content, up to 5 columns at wide desktop; tiles maintain 16:9 or square-ish 4:3 min 140 px. Participant count never overflows the header; extra names are reachable via accessible labels.
  - Channel unavailable/deleted: `ErrorState` "This channel is no longer available." / **Back to channels**.

### M4 — Friends

- **Purpose:** find friends, manage requests and blocked users, and start 1:1 calls.
- **Layout:** desktop content header "Friends"; left sidebar nav (or tab row on mobile): **All**, **Online**, **Pending** (count badge), **Blocked**; primary **Add friend** button. Mobile uses a tab row with horizontally scrollable tabs plus a trailing **Add friend** icon button, or a header **Add friend** action; tabs: All, Online, Pending, Blocked.
- **Key components:** `Tabs`, `FriendsListItem`, `FriendRequestItem`, `MemberListItem`-like user rows, `EmptyState`, `ErrorState`, `Avatar`, `PresenceIndicator`, profile overlay.
- **States:**
  - Loading: skeleton list (5 rows).
  - All/Online empty (no friends): "No friends yet" / "Add someone by their Vimto username to see when they're online and start a call." / **Add friend**.
  - Online empty with friends: "No one's online right now" / "Your friends will appear here when they come online."
  - Pending empty: "No pending requests" / "Friend requests you send or receive will show up here." / **Add friend**.
  - Blocked empty: "No blocked users" / "People you block will appear here. They can't message or call you."
  - Add friend subview: input label "Username", placeholder "username", helper "Enter their exact Vimto username." Primary **Send request**; success panel per F-06.
  - Row actions: friend rows show **Call** and **Video call** icon buttons + overflow (View profile, Block). On mobile, tapping the row opens profile; call/video icon buttons remain directly on the row for speed. Overflow actions are available in the profile and a visible "More" button.
  - Presence section labels: "Online — {n}", "Offline — {n}" as visual group headings; each row has full presence label text.
  - Offline: cached read-only + banner; actions disabled.
  - Error: "We couldn't load your friends." / **Try again**.
  - Long content/list groups: list scrolls; names truncate; presence label never truncates below its full word ("In a call" may wrap or be replaced by icon + accessible label at narrow widths; keep text wherever possible).

### M5 — User profile

- **Purpose:** show identity and relationship state; provide friend/call/block actions.
- **Presentation:** desktop centered dialog (420 px) with scrim; Android full-screen pushed sheet or large bottom sheet (max 92%). Close via X/Back/Esc/scrim.
- **Content:** banner/color header, large `Avatar` (80 px) with presence, display name, `@username`, role badges only if shown from a community member list (Owner/Admin), bio (if set), "Member since {Month Year}" optional, mutual friends count? Not in v1 (requires extra API); omit. Presence line: "Online", "Offline · Last seen {relative}" (if last-seen data available; otherwise "Offline"), "In voice", "In a call".
- **Actions by relationship:**
  - Friend: primary **Call**, secondary **Video call**, destructive/secondary **Block**, close. No text-message action exists in v1 because direct messages are not part of v1.
  - Incoming request: **Accept**, **Decline**.
  - Outgoing request: disabled **Request sent** + **Cancel request**.
  - Stranger: **Add friend**, **Block**.
  - Blocked: **Unblock** (+ explanatory helper "Unblocking doesn't restore your friendship.").
  - Self: **Edit profile** (opens Settings → Profile).
- **States:** loading skeleton while profile fetches; not-found/removed user → `ErrorState` "This user couldn't be found." / **Close**; offline actions disabled; action loading/error inline.
- **Accessibility:** dialog labelled by display name; focus trapped; initial focus on heading or first action; close returns focus to invoking element.

### M6 — Settings / You

- **Purpose:** manage own profile, account, and see future device/sound settings.
- **Presentation:** desktop dialog 720×560 px (max 90vw/85vh) with left tab list (Profile, Account, Voice & video, Notifications & sounds) and Close. Android **You** tab root: profile summary slip at top (Avatar, display name, `@username`, presence "Online") + scrollable sections or segmented sub-tabs for Profile / Account / Voice & video / Notifications & sounds; profile edit is inline on the You tab.
- **Profile section (reconciled with the shipped Phase 1 compact editor):**
  - Avatar preview showing the profile image when Avatar URL is valid and loads; otherwise a generated initials monogram on the Cordial identity fill (white initials). There is **no avatar color picker/swatches**; an image that fails to load falls back to the monogram.
  - Editable: **Display name** (required, 1–64; helper "The name shown in chats."; error "Display name must be 64 characters or fewer."), **Bio** (optional, ≤280; helper "Optional. A short note about you."; placeholder "Tell people a little about yourself."; counter always visible as `{n} / 280`), **Avatar URL** (optional, ≤512; full `http://` or `https://` image URL; helper "Optional. A direct image link (http or https, up to 512 characters)."; placeholder `https://…`; error "Enter a full http:// or https:// image URL.").
  - Read-only: Username `@handle` (helper "Signed in as @{username}. Usernames can't be changed in this release.").
  - **Save changes** primary, disabled until the form is dirty and valid; saving label "Saving changes…". The client PATCHes only fields whose trimmed value changed and sends explicit `null` when Bio or Avatar URL is cleared. **Discard changes** is a secondary/ghost button (disabled when not dirty) that restores the server values and clears errors. Success is an inline `role="status"` alert "Profile updated." (not a toast); errors render inline (offline: "You're offline. Reconnect to save your profile."; generic: "Couldn't save your profile. Try again."; 429: "Too many attempts. Try again in …").
  - In Phase 1 the editor is a compact ruled Profile slip directly in the authenticated placeholder shell (no Settings tabs yet); the future Settings dialog reuses the same fields and behavior.
- **Account section:**
  - Username (`@handle`, helper "Usernames can't be changed in this release.").
  - **Sign out:** the Phase 1 authenticated shell provides a direct tonal-vermilion `danger-outline` **Sign out** button (LogOut icon) in the header with **no confirmation dialog**. It clears the local session (and persisted refresh token), makes a best-effort server revoke without blocking, returns to Login, and shows the inline info notice "Signed out." Future Settings → Account adds a confirmation dialog: "Sign out of Vimto?" / "You'll need to sign in again on this device." / **Cancel** / **Sign out**; future sign-out also disconnects voice/calls.
  - Change password: placeholder in v1. Rendered as a disabled row "Change password — Coming in a later update" (not an active form).
  - App name/version and the footer server health line ("Server: checking…" / "Server: connected" + app/version / "Server: unreachable" + **Retry**) are implemented in the Phase 1 shell footer; no external links required.
- **Voice & video section (placeholders, visually enabled-looking but disabled with clear "Coming later" badges):**
  - Microphone select (placeholder "System default microphone"), Speaker select ("System default speaker"), Camera select ("System default camera"), each disabled with lock/soon cue and helper "Device selection is coming in a later update. Vimto currently uses your system defaults."
  - "Test microphone" disabled placeholder; "Camera preview" disabled placeholder.
  - Informational active behavior: "Microphone access is only requested when you join a voice channel or start or accept a call." plus current permission status if available ("Microphone: Allowed / Blocked / Not requested yet") with **Open settings** on Android where supported. This is the one functional element of the section if platform APIs allow; otherwise status text only.
- **Notifications & sounds section (placeholders, in-app only):**
  - Explanatory note (a flat tonal notice band, not a card): "Vimto only notifies you while the app is open. Push notifications for closed-app messages and calls are planned for a later release."
  - Disabled toggles with "Coming later" badges: "Message sounds" (off), "Message notifications" (in-app, future), "Push notifications (mobile)" (future), "Call ringtone" — show "On (in-app)" for v1 and disabled toggle? Since ringtone is active in v1, display it as a non-interactive status row "Incoming call ringtone: On while Vimto is open" and note volume is controlled by system/media volume. Keep sound behavior in §8.
- **States (future Settings dialog; Phase 1 profile editor states per §1.2):** loading own profile (skeleton), load error "We couldn't load your settings." / **Try again**, validation, saving, saved status "Profile updated.", offline (Save disabled; read-only notice).

### M7 — Community settings

**Access:** community header menu → **Community settings**. Visible to owner and admin; regular members do not see the entry (they can only view the member list and invite code? No: invite code is available to owner/admin only per product roles). If a member deep-links, show a permission error state.

**Presentation:** desktop dialog 760×580 px with tabs **Invites**, **Members**, **Channels** and a close button. Android pushed screen with app bar **Community settings**, Back, and tab row or segmented control. Header shows community avatar + name.

**Tab: Invites**
- Invite-code stamp box "Community invite code": `InviteCodeDisplay` with large Azeret Mono code split into readable groups (e.g. `VIMT-7K2Q-9XPD`), a **Copy** icon button with label, and helper "Anyone with this code can join this community. Share it only with people you trust."
- **Rotate code** secondary/danger-outline button opens confirmation dialog: title "Rotate invite code?", body "The current code will stop working immediately. People who already joined stay in the community.", fields none, buttons **Cancel** / **Rotate code** (danger). On success: code field updates, toast "Invite code rotated. The old code no longer works." Focus moves to the new code with an announcement.
- Copy success: button icon changes to check for 2 seconds, live region "Invite code copied."; failure: toast "Couldn't copy. Select the code and copy it manually."
- Loading: code skeleton; error "We couldn't load the invite code." / **Try again**.

**Tab: Members**
- Search/filter field "Search members" (client-side filter); counts "Members — {n}".
- List grouped by role: Owner, Admins, Members. Row: `MemberListItem` with avatar + presence, display name, `@username`, role `Badge`, overflow menu with actions allowed by the viewer's role:
  - Owner viewing: for admins → "Move to member"; for members → "Make admin"; for non-self others → "Kick member". Owner row has no destructive actions. Owner cannot kick/demote self; ownership transfer is out of v1.
  - Admin viewing: "Kick member" for members only; no role changes; cannot kick admins or owner.
  - Kicking opens confirmation: "Kick @{username}? They'll be removed from {community} and can only rejoin with a valid invite code." / **Cancel** / **Kick** (danger). On success the member disappears live from all clients; toast "Kicked @{username}." Kicked user's client is redirected to the channel list/no-community state with notice "You were removed from {community}." (if viewing that community).
  - Changing role has confirmation for promotion/demotion? Promotion: immediate with toast "@{username} is now an admin." Demotion: confirm "Remove admin role from @{username}?" / **Cancel** / **Remove admin**. Toast "@{username} is now a member."
- **Danger zone** (owner only, bottom of Members tab): "Delete community" danger outlined button. Confirmation dialog: title "Delete {community}?", body "This permanently deletes all channels, messages, and memberships in this community. This can't be undone.", field label `Type "{community name}" to confirm`, buttons **Cancel** / **Delete community** (danger, disabled until exact name typed). On success: close settings, remove community from rail/switcher, select fallback community or No communities, toast "Deleted {community}." On failure keep dialog open with inline error "Couldn't delete the community. Try again."
- For admin (non-owner), danger zone is absent. For everyone, owner row always has the Owner badge with a lock icon so it's clear it can't be changed.

**Tab: Channels**
- Grouped lists Text Channels and Voice Channels. Each row: drag handle? Provide accessible reorder with up/down menu actions (drag-and-drop may be added as an enhancement, but never the only method). Row shows icon, name, type label; overflow menu **Rename**, **Delete** (and **Move up** / **Move down**). Owner/admin can use all.
- **Add channel** primary button opens a small dialog/sheet: type radio/segmented (**Text channel** / **Voice channel**), name field (helper: "Lowercase letters, numbers, and hyphens; 1–32 characters."), buttons **Cancel** / **Create channel**. Errors: "A channel with that name already exists." / "Enter a channel name." / "Channel names can only use lowercase letters, numbers, and hyphens."
- **Rename channel** dialog prefilled with name; **Save**; duplicate/invalid errors inline.
- **Delete channel** confirmation: "Delete #{name}? All messages in this channel will be permanently deleted. This can't be undone." / **Cancel** / **Delete channel** (danger). Voice channel variant: "Delete {name}? Anyone connected will be disconnected." On success, members currently viewing it are redirected to the channel list/another channel with toast "This channel was deleted." Delete is not tombstoned — channel deletion is permanent and explicit.
- Empty state (no channels of a type or none at all): "No channels yet" / "Create a text or voice channel so your community can start talking." / **Add channel**.
- Loading skeleton rows; error "We couldn't load channels." / **Try again**; offline controls disabled with helper "You're offline. Reconnect to manage channels."

**General states for M7:** permission denied (hidden entry; defensive view "You don't have permission to manage this community." / **Back**), community deleted while open (close settings, toast "This community no longer exists."), offline banner; all destructive dialogs trap focus, initial focus on Cancel, and Escape cancels.

### O1 — Join community dialog

Covered in F-03. Desktop centered 400 px dialog; Android bottom sheet or full-width dialog with keyboard-aware positioning. Field label "Invite code", placeholder "e.g. VIMT-7K2Q-9XPD" (illustrative format), helper, inline error, actions **Cancel** (ghost/secondary) and **Join** (primary). Autofocus the input on desktop; Android opens keyboard only if it does not obscure actions (focus input but keep dialog above keyboard).

### O2 — Call overlay

Covered in F-08/F-09. Full-viewport overlay above the shell (`--z-call-overlay`) on a fixed opaque warm dark stage (`--color-stage-bg`) with stage card/controls and no shell interaction behind it. Centered on an opaque `--call-card-bg` stage card (1.5 px ink outline, `radius-xl` 10 px, hard print shadow; incoming/outgoing 420 px; active voice 560 px) with stage stamps for avatars/controls. Active video fills the overlay with controls overlaid. On Android, fills the screen including behind status/navigation bars, respecting safe-area insets for controls. Incoming call overlay has no close X — only **Decline** and **Accept**; outgoing has **Cancel**; active has **End call**.

**Voice-only active call:** remote `VoiceParticipantTile`-like stage with avatar and speaking ring; controls [Mute] [End call]. **Video active call:** remote video stage, self-view inset, [Mute] [Camera] [End call].

---

## 6. Microcopy guidelines

### 6.1 Voice and tone

- **Calm, direct, human.** Short sentences. No hype, no exclamation marks except none. No jargon ("WebSocket", "ICE", "SFU") in user-facing text.
- **Second person, active voice.** "Join voice" not "Voice channel joining"; "You're offline" not "Connection error 0".
- **Say what happened and what to do next.** Errors include a cause where known and one clear next step.
- **Don't blame the user.** Prefer "That invite code is invalid or has expired." over "You entered the wrong code."
- **Don't over-explain security internals.** State the rule simply ("Vimto is invite-only.").
- **Sentence case** for headings, buttons, labels, and messages. Title case only for product name "Vimto" and role names when displayed as badges (Owner, Admin, Member).
- **Ellipsis:** use the single character `…` in progress labels ("Joining…").
- **Punctuation:** complete sentences in helper/error copy end with a period; button labels and short badges have no period.
- **No dark patterns:** destructive confirmations name the exact object and consequence; cancel is always available and initially focused; no countdown pressure except the actual 30-second call ring, which is described in text on the incoming/outgoing overlay ("No answer after 30 seconds" helper is optional; the UI must still show "Calling…" and timeout state).

### 6.2 Terminology

| Concept | Use this | Not this | Notes |
|---|---|---|---|
| Private server | **Community** | Server, guild, group | "Server" may appear only in technical docs. |
| Voice channel action | **Join voice** / **Disconnect** | Connect, Leave, Hang up | "Disconnect" ends voice-channel audio. Accessible name: "Disconnect from {channel}". |
| 1:1 call actions | **Call**, **Video call**, **Accept**, **Decline**, **Cancel** (outgoing), **End call** | Leave, Hang up, Join | "End call" is used for active calls only. |
| Community membership | **Leave community** | Leave, Quit | Distinct from disconnecting voice. Must not be confused in the rail menu. |
| Invite codes | **Registration code** (account creation) vs **Community invite code** / **Invite code** (joining a community) | Generic "invite" without qualifier | Never label both simply "invite code". |
| Message removal | **Deleted message** / tombstone text "This message was deleted." | Unsend, recall | Deletion is permanent. |
| Own presence | **Online**, **Offline**, **In voice**, **In a call** | Away, DND, Busy | Mute/deafen are not presence. |
| Handle | **@{username}** | @handle, tag | Display name is shown alongside. |

### 6.3 Empty states (normative strings)

| Context | Title | Body | Action(s) |
|---|---|---|---|
| No communities | "No communities yet" | "Have an invite code? Join a private community to start chatting." | **Join with code** |
| Community switcher, no more communities | "Just the one community" | "Ask a friend for an invite code when you're ready to join another." | **Join with code** |
| No channels in community | "No channels yet" | "An owner or admin hasn't created channels yet. Check back soon." | — |
| Empty text channel | "This is the start of #{name}." | "Say hello — your first message will appear here." | — (composer active) |
| Empty voice channel | "No one's here yet" | "Join voice to start talking. Your microphone stays off until you join." | **Join voice** |
| No channel selected (desktop) | "Pick a channel" | "Choose a text or voice channel from the sidebar, or open Friends to see who's around." | — |
| No friends | "No friends yet" | "Add someone by their Vimto username to see when they're online and start a call." | **Add friend** |
| Friends exist, none online | "No one's online right now" | "Your friends will appear here when they come online." | — |
| No pending requests | "No pending requests" | "Friend requests you send or receive will show up here." | **Add friend** |
| No blocked users | "No blocked users" | "People you block will appear here. They can't send you friend requests or call you." | — |
| No member search results | "No members found" | "Try a different name or username." | — |
| No messages after delete? | Use empty text channel state. | | |
| Incoming requests empty filter? | Same as Pending. | | |

### 6.4 Errors, alerts, and status copy (normative strings)

| Context | String |
|---|---|
| Offline banner | "You're offline — messages will be available when you reconnect." |
| Offline banner (no cached content) | Title "You're offline"; body "Messages will be available when you reconnect."; action **Retry** |
| Reconnecting banner | "Reconnecting…" |
| Back online toast | "Back online." |
| Offline composer helper | "You're offline. Reconnect to send messages." |
| Offline generic action helper | "You're offline. Reconnect to continue." |
| Offline friends helper | "You're offline. Reconnect to manage friends." |
| Offline voice helper | "You're offline. Connect to the internet to join voice." |
| Offline call helper (tooltip) | "You're offline. Reconnect to start a call." |
| Offline launch, auth | "You're offline. Connect to the internet to sign in." |
| Session expired | Title "Your session has expired."; body "Sign in again to continue."; action **Sign in** |
| Invalid registration code | "That registration code isn't valid or has already been used." |
| Username taken | "That username is already taken. Try another." Follow-up link: "Already yours? Log in instead" (switches to Login with the username prefilled). |
| Invalid username | "Enter a username." / "Username must be 3–32 characters." / "Use only letters, numbers, periods, and underscores." |
| Invalid display name / password | "Enter a display name." / "Display name must be 64 characters or fewer." / "Enter a password." / "Password must be at least 8 characters." / "Password must be 128 characters or fewer." |
| Registration code field | Label "Registration code"; helper "Ask the person who invited you for a code."; empty error "Enter your registration code."; case-insensitive (server-trimmed); uppercase display is convenience only. |
| Username helper | "3–32 characters. Lowercase letters, numbers, periods, and underscores. This is how friends find you." (input lowercased; allowed `[a-z0-9_.]`). |
| Account created, auto sign-in succeeds | Enters the app directly; no notice. |
| Account created, auto sign-in fails | Login inline success notice "Account created. Sign in to continue." with username prefilled. |
| Signed out | Login inline info notice "Signed out." |
| Wrong credentials | "Incorrect username or password." |
| Login rate limited | "Too many attempts. Try again in {seconds} seconds." |
| Invalid invite code | "That invite code is invalid or has expired." |
| Already a member | "You're already a member of this community." |
| Invite join rate limited | "Too many attempts. Try again in {seconds} seconds." |
| Generic server error | "Something went wrong on our side. Try again." |
| Server unreachable (auth) | "Can't reach Vimto right now. Try again in a moment." |
| Mic permission blocked | "Microphone access is blocked. Allow microphone access in your device settings, then try again." |
| No microphone | "We couldn't find a microphone. Connect one and try again." |
| Camera permission blocked | "Camera access is blocked. Allow camera access in your device settings, then try again." |
| Camera unavailable (video call) | "Camera access is blocked. You can continue with voice only, or allow camera access and try again." Actions: **Continue voice only** / **Try again** |
| Voice connecting | "Connecting…" |
| Voice reconnecting | "Reconnecting voice…" |
| Voice connection lost | Title "Voice disconnected"; body "Check your connection and try again."; actions **Reconnect** / **Dismiss** |
| Voice join failed | "Couldn't join {channel}. Try again." |
| Voice canceled | Toast "Voice connection canceled." |
| Voice disconnected | Toast "Disconnected from {channel}." |
| Muted state | "You are muted" |
| Deafen off while mic state | "Undeafen to change your microphone." |
| Call ringing | "Calling {display name}…" then "Ringing…" |
| Incoming voice/video | "Incoming voice call" / "Incoming video call" |
| No answer | "No answer" |
| Declined | "Call declined" (caller); callee's overlay just closes. |
| Unavailable | "Unavailable" with helper "@{username} is offline." or "@{username} is on another call." |
| Call reconnecting | "Reconnecting call…" |
| Call connection lost | "Call ended — connection lost." |
| Remote ended call | "{display name} ended the call." |
| Missed call (toast after caller cancels) | "Missed call from {display name}." |
| Message send failed | Toast "Message wasn't sent. Try again."; bubble "Not sent" |
| Message delete confirm | Title "Delete message?"; body "This can't be undone."; actions **Cancel** / **Delete** |
| Message delete failed | Toast "Couldn't delete the message. Try again." |
| Profile updated | Inline `role="status"` alert in the profile editor: "Profile updated." (persists until the next edit or discard; not a toast). |
| Profile save failed | Inline alert: "Couldn't save your profile. Try again." / offline: "You're offline. Reconnect to save your profile." |
| Profile fields | Display name 1–64; Bio optional ≤280 with "0 / 280" counter; Avatar URL optional ≤512 `http(s)` link; **Save changes** / "Saving changes…"; **Discard changes**. |
| Invite code copied | Live region "Invite code copied." |
| Invite code copied (toast optional) | "Invite code copied." |
| Invite code copy failed | Toast "Couldn't copy. Select the code and copy it manually." |
| Invite code rotated | Toast "Invite code rotated. The old code no longer works." |
| Rotate confirm | Title "Rotate invite code?"; body "The current code will stop working immediately. People who already joined stay in the community."; actions **Cancel** / **Rotate code** |
| Kick confirm | Title "Kick @{username}?"; body "They'll be removed from {community} and can only rejoin with a valid invite code."; actions **Cancel** / **Kick** |
| Removed from community (kicked user) | "You were removed from {community}." |
| Delete community confirm | Title "Delete {community}?"; body "This permanently deletes all channels, messages, and memberships in this community. This can't be undone."; field label `Type "{community}" to confirm`; actions **Cancel** / **Delete community** |
| Delete channel confirm | Title "Delete #{name}?"; body "All messages in this channel will be permanently deleted. This can't be undone."; actions **Cancel** / **Delete channel** |
| Delete voice channel confirm | Title "Delete {name}?"; body "Anyone connected will be disconnected. This can't be undone."; actions **Cancel** / **Delete channel** |
| Deleted community toast | "Deleted {community}." |
| Channel deleted while viewing | Toast "This channel was deleted." |
| Sign out confirm (future Settings → Account) | Title "Sign out of Vimto?"; body "You'll need to sign in again on this device."; actions **Cancel** / **Sign out**. Not present in Phase 1, where the shell's **Sign out** button signs out directly with no confirmation dialog. |

Placeholders in braces are replaced with real values and never shown literally.

### 6.5 Button and label wording rules

- Buttons are verb-first and specific: **Join voice**, **Create account**, **Send request**, **Save changes**, **Delete message**, **Rotate code**, **End call**. Avoid generic "OK" and "Submit".
- Secondary/cancel wording is consistent: **Cancel**, **Close**, **Back**, **Dismiss**, **Try again**, **Retry**. Use **Try again** for user-initiated retry buttons; **Retry** is reserved for per-message resend and offline banner actions, matching this doc.
- Loading labels keep the verb and append an ellipsis: "Create account" → "Creating account…"; "Sign in" → "Signing in…"; "Save changes" → "Saving changes…".
- Icon-only buttons always have an accessible name that matches the visible tooltip/label ("Mute", "Unmute", "Deafen", "Undeafen", "Disconnect", "More actions", "Copy invite code"). Where space allows on primary mobile controls, show text.

---

## 7. Accessibility (WCAG 2.2 AA)

### 7.1 Conformance commitments

- Text and essential icons meet contrast requirements (see `DESIGN_TOKENS.md` for measured pairs). Body text ≥ 4.5:1; large text/UI graphics ≥ 3:1.
- All functionality is operable by keyboard on desktop and by screen reader/TalkBack on Android.
- Target sizes: ≥ 44×44 px on touch; ≥ 32×32 px pointer targets on desktop with adequate spacing (WCAG 2.2 target-size minimum 24×24 is exceeded).
- Content reflows at 320 CSS px width and at 200% zoom without loss of functionality; no horizontal scrolling for text content. Windows app supports text scaling via OS settings; layouts use relative type tokens where feasible.
- No flashing content above 3 Hz. Ringing/speaking pulses are slow and disabled under reduced motion.
- Errors are programmatically associated with fields, described in text, and never conveyed by color alone.

### 7.2 Keyboard navigation and focus order (desktop)

**Global focus order in the main shell:**
1. Skip link (visually hidden until focused): **Skip to content**.
2. Community rail: Friends → communities (roving tabindex; Up/Down moves, Enter/Space activates, Home/End jump) → Join community (+) → You/Settings.
3. Sidebar: community header menu → channels or Friends nav items → user panel settings button. Roving tabindex within channel lists (Up/Down moves focus between channels, Enter/Space selects; Tab moves out to next region).
4. Content header: member list toggle → header menu.
5. Content body: message list (Tab enters at the most recent focusable message action or first interactive element; PageUp/PageDown/Home/End scroll the message list when it has focus) → composer → Send.
6. Member list (when open): member rows/actions.
7. Voice control bar (when visible), then connection banner only if it contains a focusable Retry (banner appears at top of content in DOM order; focus does not move automatically when it appears).

**Rules**
- **Focus visible always:** a 2 px high-contrast focus ring with a 2 px offset (tokens in `DESIGN_TOKENS.md`). Never use `outline: none` without an equivalent visible focus indicator.
- **DOM order matches visual order.** Do not use positive `tabindex`. Rail/sidebar/roving lists use a single tab stop plus arrow-key navigation.
- **Overlays trap focus.** Modal, bottom sheet, settings dialog, community settings, join dialog, profile, and call overlays trap Tab/Shift+Tab, set initial focus to the first meaningful element or dialog heading, and restore focus to the invoking control on close (unless the invoking control no longer exists, in which case focus moves to the content heading or next logical container).
- **Esc** closes the topmost overlay/menu/sheet/tooltip, equivalent to Cancel. Esc does **not** dismiss an incoming or active call (explicit Decline/Accept/End call only); Esc/Back cancels outgoing ringing.
- **Message actions:** hovering a message reveals quick actions and a visible **More actions** button; keyboard focus within the message (`focus-within`) reveals the same actions. The "More actions" button is always reachable by Tab. `Shift+F10` or the Context Menu key opens the same menu; arrow keys navigate menu items, Home/End jump, Esc closes and returns focus to the message's More actions button.
- **Menus/popovers:** trigger has `aria-haspopup="menu"` and `aria-expanded`; menu items use `role="menuitem"`; arrow keys/Home/End move; typing does not need typeahead in v1; Esc closes and returns focus to trigger.
- **Composer:** Enter sends, Shift+Enter newline on desktop. If IME composition is active (e.g., Japanese/Chinese/Korean input), Enter confirms composition and does not send. Screen-reader users can disable Enter-to-send? Not required in v1; Shift+Enter and Enter behave as native textarea semantics except send; describe the send shortcut in the composer's accessible help text ("Press Enter to send, Shift+Enter for a new line").
- **Drag-and-drop is never required.** Channel reordering (if present) has menu alternatives.

### 7.3 Keyboard shortcuts (desktop; reserved on Android hardware keyboards)

| Shortcut | Action | Scope / rules |
|---|---|---|
| `Esc` | Close topmost overlay/menu/sheet/tooltip; equivalent to Cancel/Decline for outgoing call ringing. | Never ends an active call or declines an incoming call. Does not disconnect voice. |
| `Ctrl+Shift+M` (Windows) / `Cmd+Shift+M` (macOS if ever supported) | Toggle mute while connected to a voice channel or active 1:1 call. | Only active when in voice/call. Does not trigger mic permission. If deafened, shows toast/tooltip "Undeafen to change your microphone." and does not unmute. Never fires while focus is in a text field unless the shortcut includes Ctrl/Cmd (it does). |
| `Ctrl+K` / `Cmd+K` | **Quick switcher — future.** | Reserved, not bound in v1; no dead UI or hidden behavior. Documented here for future. |
| `Enter` / `Shift+Enter` | Send / newline in the composer. | Not active in other inputs. |
| `Tab` / `Shift+Tab` | Move focus. | Standard. |
| `Space` / `Enter` | Activate buttons, links, rail/channel items. | Buttons activate on Space/Enter; links on Enter. |
| `PageUp` / `PageDown` / `Home` / `End` | Scroll focused message list. | Only when message list or a message is focused. |
| `↑` / `↓` / `Home` / `End` | Navigate menus, tabs, rail, channel list, member list. | Roving tabindex pattern. |

No single-key shortcuts (e.g., plain `M`) are enabled in v1, avoiding conflicts with typing and screen-reader quick navigation. Shortcuts are not customizable in v1.

### 7.4 Screen reader and semantics

- **Landmarks (desktop shell):** `<header>` for content header, `<nav aria-label="Communities">` for rail, `<nav aria-label="Channels in {community}">` or `"Friends navigation"` for sidebar, `<main>` for content, `<aside aria-label="Members">` for member list, `<region aria-label="Voice controls">` for voice bar, banner as `role="status"` (offline/reconnecting) or containing an alert only when immediate action is required.
- **Headings:** one `h1` per screen/view (channel name `# general`, "Friends", "Settings", "Community settings"). Section headings (`Text Channels`, `Voice Channels`, `Online — 3`) are `h2`/`h3` with accessible names.
- **Dialogs:** `role="dialog" aria-modal="true"` with `aria-labelledby` pointing to the title and `aria-describedby` for explanatory body when present. Bottom sheets use the same dialog semantics.
- **Messages:** rendered as a list (`role="list"` with `role="listitem"`), each message group/article labelled by author and time. Author name, timestamp (with full date/time in accessible label), "edited" marker, and tombstone text are all in the accessibility tree. Pending state has accessible text "Sending" / "Not sent".
- **Live regions:**
  - Polite: new message in the open channel when the user is not actively typing? To avoid interrupting typing, announce only when the message list is focused or via a single concise live-region message "New message from {author} in #{channel}" while the user is in the composer; do not read full message bodies while typing. Typing indicators are not announced. Back-online toast, calls state changes ("Calling {name}", "Ringing", "{Name} accepted the call", "Call ended"), voice state changes ("Connected to {channel}", "You are muted", "Microphone access is blocked"). Toast messages use a polite status region except errors that need immediate attention, which use `role="alert"` sparingly.
  - Unread count changes are reflected in accessible names and not announced on every event.
- **Icons:** decorative icons have `aria-hidden="true"`; icon-only controls require an accessible name via `aria-label` or visually hidden text. Status icons that convey information (presence, mute, role lock) include accessible text or are paired with visible text.
- **Toggles:** mic, camera, and deafen use `aria-pressed` (toggle button pattern) with a stable accessible name and separate visible status text. Mute: accessible name "Mute microphone", `aria-pressed="true"` when muted, with visible status "You are muted". Camera: accessible name "Camera", `aria-pressed="true"` when the camera is on, with visible status "Camera off" when off; the desktop tooltip names the next action ("Turn camera off" / "Turn camera on") without changing the accessible name. Toggle icons swap (Mic/MicOff, Video/VideoOff) and use neutral pressed surfaces, never vermilion, so "off" does not read as an error. For buttons that change both label and action (e.g., "Copy" → "Copied"), announce via live region.
- **Forms:** visible labels are always present (no placeholder-only fields). Helpers/errors use `aria-describedby`; invalid fields use `aria-invalid="true"`. Required fields are indicated with visible "(required)" or helper text and `aria-required="true"` rather than an unexplained asterisk.
- **Timers:** call duration is not an ARIA live region (do not announce every second). The 30-second ringing timeout is announced through state changes ("No answer"). Toasts auto-dismiss after a duration but are not the sole carrier of essential information (errors also persist inline or in the relevant surface).

### 7.5 Presence and status: never color alone

Every presence display combines **color + icon/shape + text**:

| Presence | Icon/shape | Text label | Color token (dark/light) |
|---|---|---|---|
| Online | Filled circle with a small check/center dot; avatar dot is solid with a dark cutout ring | "Online" | `--color-presence-online` |
| Offline | Hollow ring (or filled circle with slash in list views) | "Offline" (plus "· Last seen 2h ago" if available) | `--color-presence-offline` |
| In voice | Speaker glyph inside a circle | "In voice" (participant row in a voice channel may add channel name; presence indicator itself says "In voice") | `--color-presence-voice` |
| In a call | Phone handset glyph inside a circle | "In a call" | `--color-presence-call` |

- Presence dots on avatars are compact; their accessible name always includes the text label (e.g., `Avatar for Sam, Online`). Tooltips/long-press reveal the text label for help.
- Muted/deafened in voice uses mic-off/headphone-off icons + accessible label, plus "You are muted" for self. It never changes the presence label.
- Role badges use text ("Owner", "Admin") plus optional lock/shield icon; color is supplementary.
- Unread state uses a count/dot plus accessible "unread" text; active/selected navigation uses indicator shape + weight + `aria-current`.
- Error fields use red text, error icon, message text, and `aria-invalid`; never a red border alone.

### 7.6 Motion and reduced motion

- Honor `prefers-reduced-motion: reduce` at the OS/browser level on both Windows and Android.
- Reduced motion removes: sheet/dialog slide and scale transforms, rail selection slide, speaking-ring pulse, typing-dot bounce, message enter animation, and skeleton shimmer. Replace with instant state changes or a short ≤ 100 ms opacity change. Progress spinners remain as non-flashing static/rotating indicators? Under reduced motion, use a static progress indicator or very slow rotation; never a pulsing ring.
- No parallax, autoplaying decorative animation, or confetti. Toasts appear/disappear without sliding under reduced motion.
- Voice speaking indication under reduced motion uses a static 2 px accent border on the tile (not a pulsing ring); still paired with optional "Speaking" label for screen readers.
- Haptics on Android (long-press, incoming call) are optional enhancements and never the only feedback.

### 7.7 Captions, transcripts, and other out-of-scope accessibility notes

- **Captions, live transcription, and call recording are out of scope for v1.** Real-time voice/video calls will have no captioning or transcript. The UI must not show fake/nonfunctional "CC" controls. This is a known accessibility gap for deaf/hard-of-hearing users; captions/transcripts are recommended for a later phase and should receive a dedicated design and compliance review before being shipped.
- **Screen sharing, file sharing, group video calls, and push notifications** are Phase 2 placeholders and are not present as interactive controls in v1; placeholder settings rows are clearly labelled "Coming later" and disabled.
- **No voice-to-text fallback** exists for 1:1 calls in v1; deafened users can still use text channels. Incoming calls can be declined and followed up in a text channel.
- **RTL and localization** are not supported in v1; copy is English-only and laid out LTR. Tokens use logical spacing concepts where practical for future localization.

---

## 8. Notifications and sounds (v1: in-app only)

**Scope:** v1 has **no push notifications** (no APNs/FCM/Web Push), no Windows toast notifications, no Android system notifications, and no email. Notifications exist only while the Vimto app is open.

| Event | In-app signal | Sound | Placeholder / future |
|---|---|---|---|
| Incoming 1:1 voice/video call | Full-screen `CallOverlay` with Accept/Decline; app must be foreground/open. | Looping ringtone (default on while app is open; respects system/media volume). Stops immediately on Accept, Decline, Cancel, or 30 s timeout. | Custom ringtone, vibration patterns, push/OS call UI later. |
| Outgoing call ringing | Overlay shows "Calling…" / "Ringing…"; 30 s timeout visible through status changes. | Optional subtle ringback placeholder (off by default; no ringback tone required in v1). | Ringback settings later. |
| New message in another channel | Unread count/dot on channel + aggregate dot on community rail/switcher; Friends-style no badge for own messages. | Off by default (no message chime in v1). | Per-server/channel notification settings, message sounds later. |
| New friend request | Pending badge count on Friends (sidebar/rail/bottom tab) + list row on arrival. | Silent. | Push later. |
| Friend request accepted | Friends list updates live; toast "You and @{username} are now friends." for the accepter; the requester sees the friend appear live (and a toast "@{username} accepted your friend request." if online). | Silent. | — |
| Kicked / community deleted / role changed | Toast + navigation change if viewing; live refresh of lists. | Silent. | — |
| Offline / reconnecting / back online | `ConnectionBanner` + "Back online." toast. | Silent. | — |

**Rules**
- Sound is supplementary: every sound event has a visible in-app signal. Never rely on audio alone. Android may use in-app vibration for incoming calls only if the platform supports it without extra permissions; otherwise omit.
- Because calls and messages only arrive while the app is open, Settings → Notifications & sounds explicitly states: "Vimto only notifies you while the app is open. Push notifications for closed-app messages and calls are planned for a later release."
- Phase 0 shell health status ("Server: connected/unreachable") is informational and does not trigger sound or toast.
- Respect system "Do Not Disturb"/mute for audio output; no in-app override. No in-app "Do Not Disturb" presence state in v1.

---

## 9. Phase 2 placeholders and explicit non-goals for v1

These are represented only as clearly disabled placeholders or documentation notes; no dead interactive controls are shipped.

| Item | Phase 0/v1 treatment |
|---|---|
| Screen sharing | Not shown in v1 call controls. Reserved future control slot in the call overlay control cluster; do not render a disabled button during calls (keeps controls clean). |
| File sharing | No attachment button in the composer; no drag-and-drop upload affordance. Empty text channel copy does not mention files. |
| Group video calls | No "add caller" or group call UI. Voice channels support multiple participants for audio only in v1; video is 1:1. |
| Push notifications | Settings row marked "Coming later"; in-app-only explanatory card (§8). |
| Direct messages (text) | Not in v1; no "Message" action on friends/profiles. |
| Community creation UI | Not in v1. Communities are created/seeded out of band; rail/switcher CTA is **Join community** only. |
| Changing username / password / email | Username immutable in v1; password change and email are placeholders or absent. |
| Avatar image upload | No file upload in v1. Profile edit accepts an optional direct image URL (`http`/`https`, ≤512 characters); otherwise the avatar is a generated initials monogram on the Cordial fill. There is no avatar color picker. |
| Custom status, DND/away, read receipts, reactions, threads, search | Not in v1; no placeholders in the main UI. |
| Shortcuts customization, quick switcher | Reserved; Ctrl/Cmd+K documented only. |

---

## 10. Contract assumptions for the lead (to align with backend/architecture)

These are UX-level assumptions embedded in the copy and flows. If the backend contract differs, update the affected labels/states in this document rather than silently diverging in the UI.

1. **Credentials:** username + password sign-in. Usernames are normalized lowercase and must be 3–32 characters from `[a-z0-9_.]`; registration accepts a single-use, trimmed, **case-insensitive** registration code plus username, display name (1–64 characters), and password (8–128 characters). No email is collected. Profile updates accept display name (1–64), optional bio (≤280), and optional `avatar_url` (≤512, full `http`/`https` URL).
2. **Register then login:** `POST /v1/auth/register` creates the account only (201 `{ user }`) and does not issue a session. On 201 the client immediately calls login with the same username and password and enters the app on success. Only if that automatic login fails does it land on Login with the username prefilled and the notice "Account created. Sign in to continue." Login remains available for all subsequent sign-ins.
3. **Session storage:** in Tauri, the refresh token is persisted through the Rust `secure_store` commands in OS credential storage (Windows Credential Manager; platform keychain/secure store where available) so the app can restore a session on launch (F-02). In the non-Tauri browser dev preview, the refresh token is kept in module memory only, ends on page reload, and is never written to web storage; the UI notes this on both auth and authenticated screens. Later phases restore the last community after the bootstrap fetch.
4. **Bootstrap payload:** own profile, communities, channels per community, unread counts, friends summary, incoming pending-request count, and presence can be fetched in one or few calls so the shell can restore without waterfalls.
5. **Realtime events needed:** message created/deleted, typing (optional), presence updates (online/offline/in-voice/in-call, optional last seen), voice channel participant updates and speaking state, friend request lifecycle, member/role/channel changes, call signaling (ring/accept/decline/cancel/timeout/end). Message send acknowledgements carry an idempotency key/client nonce so pending bubbles reconcile and retry never duplicates.
6. **Caching for offline reading:** offline banner copy promises "messages will be available when you reconnect." For read-only offline browsing to work, the client needs a local cache (at minimum the last opened community/channel and recent messages). If Phase 0 cannot ship a cache, show the offline banner plus an `ErrorState` ("Messages will be available when you reconnect.") inside content rather than blank space; do not change the promise of the banner.
7. **Voice/call transport:** the UI needs connection-state events (requesting permission, connecting, connected, reconnecting, disconnected, failed) and remote media/mute state; speaking detection; a 30-second server-supported ring timeout with explicit timeout/cancel/decline events.
8. **Last seen:** optional. When the backend does not provide it, render only "Offline" and never invent timestamps.
9. **Community/channel permissions:** UI hides or disables actions based on the viewer's role and server-returned capabilities; the server remains authoritative. Role names come from the server but map to Owner/Admin/Member badges.
10. **Deletion semantics:** message deletion replaces content in place (tombstone) and is pushed to all clients in real time; community/channel deletion is permanent and redirects viewers.
