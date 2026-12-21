# Vimto UX Specification

**Status:** Phase 0/1 design baseline — visual identity replaced with **Vimto — Modern Cordial** and the owner-picked **Concept A “Meet” V** logo (source: Stitch export `stitch_v_mto_design_system_shell/`; see `BRAND.md`).  
**Product:** Vimto — "Private communication, without the bloat."  
**Clients in scope:** Windows PC (Tauri 2 desktop) and Android phone (Tauri 2 mobile), sharing one React + TypeScript UI.  
**Companion documents:** `docs/design/BRAND.md` (Modern Cordial concept, Meet V logo geometry, palette/type rules, voice), `docs/design/DESIGN_TOKENS.md` (authoritative tokens + contrast), `docs/design/COMPONENTS.md`, `docs/design/WIREFRAMES.md`.

This document defines behavior, structure, copy, and accessibility. Visual values and the "Modern Cordial" direction live in `BRAND.md` and `DESIGN_TOKENS.md` (§0–§10); component anatomy and states live in `COMPONENTS.md`; ASCII layouts live in `WIREFRAMES.md`. Flows, information architecture, states, accessibility and microcopy below are preserved from the validated baseline; only visuals, shell regions and exported action labels changed. Phase 1 behavior shipped in `apps/desktop` is marked where relevant.

---

## 1. Product principles

| Principle | What it means in the product | Practical rule |
|---|---|---|
| **Private by default** | Identity is invite-gated; communities are join-by-code; presence is deliberately small. | Registration requires a valid registration code. No public directory, discoverability, or "people you may know". Only exact usernames can receive friend requests. |
| **Low-noise** | The UI should feel calm even when several conversations are active. | No read receipts, no reaction leaderboards, no promotional surfaces, no badge counts unless they change what the user should do next. Unread counts exist only for channels, pending requests, and the Friends entry. |
| **Explicit media consent** | The microphone and camera are never activated as a side effect of opening the app, opening a community, or clicking a channel. | Joining voice or starting/accepting a call is always a deliberate action on a labelled button. The OS permission prompt is requested only after that action. Mute/deafen are local UI states and are never broadcast as presence. |
| **Desktop + Android parity** | Every feature is reachable on both clients with equivalent meaning, not identical layouts. | Desktop uses hover and keyboard; Android uses touch, long-press, bottom sheets, and the system Back gesture. No feature is hover-only, and no feature is touch-only. |
| **One voice, one vocabulary** | Buttons, dialogs, and empty states use the same words everywhere. | See the terminology table in §6.2. "Community" is the user-facing word for a server. Voice rooms are joined and left; calls are accepted and ended. |
| **Accessible by construction (WCAG 2.2 AA)** | Accessibility is part of each component and flow, not a later audit. | Visible focus, 44 px touch targets on Android, 4.5:1 text contrast, never colour alone for status, reduced-motion support, and keyboard-complete desktop flows. |
| **Honest about state** | The interface never pretends something succeeded or is live when it is not. | Loading, sending, reconnecting, offline, and denied-permission states have explicit copy. Tombstones replace deleted messages rather than silently removing them. |
| **Calm, editorial, modern** | The UI should feel like a focused private workspace built with restraint — recognisable through proportion, type and one carmine accent rather than decoration. | **Modern Cordial**: one 256 px sidebar (community switcher, plain channel rows, On Air card, self row + small Meet V mark/wordmark), centered `max-w-3xl` reading stream (`max-w-4xl` Friends), flat Radix-style tonal surfaces with 1 px hairlines, carmine `#C82838` only for primary actions/dots, Instrument Sans + JetBrains Mono only, and the **Meet V** tile logo. No server icon rail, no permanent right member column, no all-caps channel headers, no numbered ledger, no stamps/seals/droplets, no gradients/glass/glow. See `BRAND.md` and `DESIGN_TOKENS.md` §0–§3. |

### 1.1 Brand and visual direction — Vimto, Modern Cordial

**Concept:** *Vimto — Modern Cordial.* A calm, editorial-grade community workspace in the spirit of Linear, Are.na and Cosmos restraint rather than Discord's multi-rail silhouette. Warm Radix-style charcoal/sand neutrals, one decisive carmine accent, generous centered content, and a tactile flatness made from tonal stepping, hairlines and type rather than shadows or decoration. Full brand story, logo geometry and voice rules live in **`BRAND.md`**.

**Logo & wordmark — Concept A “Meet” V**

- **Mark:** rounded-square tile (`100×100` reference: `rect x=2 y=2 width=96 height=96 rx=24`) with two round-capped thick strokes forming a V that meets at the bottom: left `M27 27 L50 74`, right `M73 27 L50 74`, `stroke-width` 13 at 92 px (scale hairline/V widths with size per `BRAND.md` §4). Two voices meeting = connection, not a drink. Dark: tile `#1E1E1C`, hairline `#2E2E2B`, left `#EEEEEC`, right `#E5484D`; light: tile `#EEEEEC`, hairline `#D8D6D0`, left `#111110`, right `#C82838`. Sizes 92 / 48 / 32 / 20 px. No droplet, seal, measure, or cordial cues.
- **Wordmark:** `Vimto` in **Instrument Sans 800, letter-spacing −0.03em** — plain `i`, no dot, no tittle, no serif. Lockup = tile mark + 12–14 px gap + wordmark; accessible name "Vimto"; mark decorative when text is adjacent.
- **Typography:** **Instrument Sans** handles display/auth headlines (`display` 36/42 700, `display-sm` 28/34 700, `headline` 24/30 700), the 800 wordmark, all titles, body, labels and buttons. **JetBrains Mono** handles timestamps, `@username`, counts, invite codes and shortcuts only. **Every serif/display face is retired** — no serif anywhere. No runtime font CDN; two local OFL woff2 families.

*Brand name note: "Vimto" matches an existing beverage trademark; the identity deliberately avoids drink/droplet cues. Treat the name as a private/working codename if the project goes public (not legal advice).*

**Palette, surface & shape (summary; exact tokens/contrast in `DESIGN_TOKENS.md` §2–§6)**

- **Dark default:** canvas `#111110`, sidebar/cards `#191918`, main container `#1E1E1C`, high `#262624`, highest/selected `#31312E`, variant `#2A2A28`, hairline `#2E2E2B`, outline `#7C7B74`; text `#EEEEEC`, secondary `#B5B3AD`.
- **Light:** canvas `#FDFDFC`, sidebar/cards `#F9F9F8`, container `#F1F0EF`, high `#E9E8E6`, highest `#E2E1DE`, wells `#FFFFFF`, hairline `#CFCECA`, outline `#8D8D86`; text `#21201C`, secondary `#63635E`.
- **Carmine accent:** `#C82838` primary fill with white text (5.50:1); on dark `#C82838` is **fill-only** (3.43:1 on canvas) and `#FFB3B1` is the text/icon accent (11.10:1); light primary `#A50423` (white 7.95:1). Status: success `#30A46C` (text grades `#3DD68C` dark / `#146C43` light), warning `#E5A000` (text `#E5A000` dark / `#8A5A00` light), error `#FFB4AB` dark / `#BA1A1A` light (containers `#93000A` / `#FFDAD6`), teal info `#7DD4DD` / `#005B61`.
- **Shape/depth:** flat tonal stepping + 1 px hairlines; **no elevation/drop shadows, glass, blur, gradients or print shadows**. Radii: 4/6/8 px controls, 12 px cards/composer/voice rows, 16 px auth/dialog/bottom-sheet/call cards, 24 px reserved, full only for avatars/dots/pills/counts/call controls/call bar.
- **Motion:** 120 ms ease-out state change, 200 ms `cubic-bezier(0.2,0,0,1)` entry, 140 ms `cubic-bezier(0.3,0,1,1)` exit; no press translations or bounce; reduced motion removes transforms/slides/pulses/shimmer.

**Visual placement map**

| Surface | Modern Cordial signature | Notes |
|---|---|---|
| Splash / restore | Centered Meet V mark + `Vimto` lockup, quiet spinner, muted status | No seal/measure/poster |
| Auth Sign In / Create Account | Centered `max-w-md` card (`surface-low`, 16 px radius, hairline), Meet V lockup, segmented `Sign In | Create Account` tabs, rounded fields, carmine full-width submit | Mobile same column without card, 16 px padding |
| Workspace shell | Single 256 px sidebar: community switcher, plain channel rows (`general`, `match-clips`, `patch-notes`, voice `lounge` + count), On Air card, self row + 20 px mark/15 px wordmark | No rail, no right member column, no numbering |
| Chat stream | Header `general` `title-lg` + topic, avatar-stack member popover, `⌘K` search; centered `max-w-3xl` rows (32 px avatar, name + mono time, 15/22 body, neutral names); 12 px composer card with quiet tool row + carmine `Send` | Timestamps hover/focus desktop, always visible mobile; no bubbles |
| Friends | Sidebar filters `People / Online / Requests / Blocked`; centered `max-w-3xl`/`max-w-4xl`: `Online` header, Add by username card, hairline divided rows with 36 px avatars, presence dot+text, quiet `Voice / Video / Remove` actions | `Add Friend` carmine; mobile filters as underline strip |
| Voice room / calls | Roster sidebar: success dot + room name + mono timer, participant rows with 40 px avatars + 2 px success speaking ring + `Speaking`/`Listening`/`Muted`, quiet Mute/Deafen + carmine `Leave`; dark full-bleed 1:1 stage, `HD Video` pill, PiP self-view, round control bar, carmine `End Call` | On Air card shows `Join`/`2 in room`; mini-bar on mobile |
| Empty / error / offline | Lucide icon + Instrument Sans title/body + carmine primary or secondary action; offline strip with warning icon and text | No seal, no motif, no decorative numbering |

The authoritative values, font/icon specs, contrast pairs and component tokens are in `DESIGN_TOKENS.md`; brand rationale and logo geometry are in `BRAND.md`. Flows, naming and normative copy below are unchanged except action labels aligned with the export.

### 1.2 Implementation status

`apps/desktop` implements the Phase 1 auth slice and an authenticated placeholder shell. The frontend is concurrently applying **Modern Cordial** from the same Stitch export; this document and tokens match that export.

- **Auth screens (A1–A3) — behavior shipped, Modern Cordial restyle target:** Splash/restore, restore-failed, Sign In and Create Account flows are implemented; Sign In / Create Account swap via the segmented tabs. Flow logic and validation from F-01/F-02 remain normative (case-insensitive registration codes, 3–32 `[a-z0-9_.]` usernames, 8–128 passwords, 201 → immediate automatic sign-in with Sign In fallback). Visual target: centered `max-w-md` card with Meet V + Instrument Sans `Vimto` lockup, segmented `Sign In | Create Account`, rounded `surface-lowest` fields, carmine submit.
- **Placeholder authenticated shell — behavior shipped, Modern Cordial restyle target:** masthead with Meet V mark + `Vimto` lockup (Instrument Sans 800) and user block (avatar image URL or uniform-surface monogram, display name, `@username` mono, direct **Sign out** error-tonal/ghost button with LogOut icon and no confirmation dialog in Phase 1). Main uses two flat `surface-low` cards (`You're in` membership card with hairline-divided `Communities` / `Messaging` / `Voice` rows and quiet `Coming later` pills; compact Profile card) and a colophon footer (`Server: checking…` / `Server: connected` + app/version / `Server: unreachable` + Retry). Browser preview shows the memory-only session note. No seal/motif/numbering.
- **Compact Profile editor (current baseline for Settings → Profile):** Display name required 1–64 helper "The name shown in chats."; Bio optional ≤280 helper "Optional. A short note about you." placeholder "Tell people a little about yourself." counter always shown `{n} / 280`; Avatar URL optional ≤512 full `http(s)` image URL helper "Optional. A direct image link (http or https, up to 512 characters)." placeholder `https://…`. **Save changes** disabled until dirty+valid (`Saving changes…`); PATCHes only changed fields, sends explicit `null` to clear Bio/Avatar URL; **Discard changes** restores; success inline `role="status"` alert "Profile updated."; inline errors (offline "You're offline. Reconnect to save your profile."; fallback "Couldn't save your profile. Try again."). Username immutable, helper "Signed in as @{username}. Usernames can't be changed in this release." No avatar colour picker; failed image URL falls back to monogram. Avatar monogram is uniform surface-highest with theme foreground (no Cordial fill).
- **Not yet implemented (design targets from export/UX):** single-sidebar workspace with channels and messages, Friends (People/Online/Requests/Blocked, Add by username), voice room/On Air card, 1:1 calls, community settings (General/Invites/Members/Channels), full tabbed Settings dialog, confirmation dialogs (including Settings → Account sign-out confirmation), and runtime empty/loading/offline states. Sections M1–M7/O1–O2 and `WIREFRAMES.md` beyond Phase 1 auth/shell are forward targets from the approved export.

---

## 2. Information architecture

### 2.1 Sitemap

```text
Vimto
├── Bootstrap
│   ├── Restoring session (valid stored session)
│   ├── Session expired -> Sign In
│   └── First run / signed out -> Auth
├── Auth (centered card, segmented tabs)
│   ├── Sign In
│   └── Create Account (requires registration/registration invite code)
└── Main app shell (single 256px sidebar + centered content stream)
    ├── Workspace (channels)
    │   ├── Community switcher (switch community, Join with code, Friends, Profile/Settings, Sign Out; Create community out of v1)
    │   ├── Channel list (plain text + voice rows; active dot, unread dot, voice count)
    │   ├── Text channel view (centered editorial message stream + composer card)
    │   ├── Voice room view (roster sidebar + stage; Join/Leave; On Air card)
    │   ├── Join community dialog (invite code)
    │   └── Community settings (General / Invites / Members / Channels; owner-only delete)
    ├── Friends (sidebar swaps to People / Online / Requests / Blocked)
    │   ├── Online/People list with quiet Voice / Video / Remove actions
    │   ├── Add by username card
    │   ├── Pending requests (incoming + outgoing)
    │   ├── Blocked users
    │   └── User profile dialog (call, friend, block, add friend)
    ├── You / Profile & Settings
    │   ├── Profile edit
    │   ├── Account
    │   ├── Voice & video (device settings placeholders)
    │   └── Notifications & sounds (placeholders)
    ├── Persistent voice presence: On Air card in sidebar (desktop) / mini-bar + expanded sheet (mobile)
    └── Call overlay (incoming ring, outgoing ring, active 1:1 voice/video call, full-bleed dark stage)
```

### 2.2 App shell regions

| Region | Desktop (≥1024 px) | Compact desktop (768–1023 px) | Android (<768 px) |
|---|---|---|---|
| **Single sidebar** | Fixed **256 px** `surface-low` column with right hairline: community switcher at top (plus Friends link/trigger), plain channel rows or Friends text filters, On Air card when a voice room is active, footer self row + Meet V mark/tiny `Vimto` wordmark. | 256 px overlay drawer, closed by default, opened by `Menu` button in content header; scrim; focus trapped until closed. | Not persistent: opens as overlay drawer/bottom sheet from the 56 px top bar `Menu` button; community switcher lives in the drawer/top bar. |
| **Server icon rail** | **None** (retired; no 64/72 px rail). | None. | None. |
| **Content area** | Flexible; centered reading column `max-width: 768px` for chat/composer, `896px` for Friends (768 px export mock acceptable); voice room uses 256 px roster sidebar + dark stage. | Fills remaining width, minimum 360 px; same centered columns with reduced padding. | Single pane; pushed screens replace the previous screen; full width with 16 px padding. |
| **Member list** | **No permanent right column.** Member count/avatar-stack pill in the channel header opens a member dialog/popover (same data grouped Owner/Admin/Member ordered by presence then name). | Same as desktop; popover/dialog. | Avatar-stack count pill in top bar opens a member sheet/drawer. |
| **Voice presence** | **On Air card** pinned in the sidebar when connected/active (`lounge`, `2 in room`, overlapping avatars, carmine `Join`/state). Voice room screen replaces the sidebar with the roster sidebar. | Same sidebar card; voice room roster sidebar. | 44–56 px mini-bar docked above bottom safe-area/tab edge (expand for controls, Mute/Deafen, Leave) + voice screen bottom controls. |
| **Connection banner** | Top of content area, below content header. | Same. | Top of current screen, below safe-area inset/top bar. |

### 2.3 View model rules

- The **selected community**, **selected channel**, and **open pane** are client state. The last selected community is persisted per user; when possible the last selected channel is also persisted.
- **Friends** is a peer destination in the single sidebar/community switcher, not a channel inside a community. Selecting Friends swaps the sidebar's channel list for the Friends text filters (`People / Online / Requests / Blocked`) while keeping the 256 px single sidebar on desktop (mobile: replaces screen content and shows the filter strip).
- **Community switcher owns community-level chrome:** switching communities, **Join with code**, **Friends**, **Profile / Settings**, and **Sign out**. There is no separate server rail; no desktop "+" rail button.
- **Profile/Settings ("You")** opens from the sidebar footer self row / community switcher menu (dialog on desktop, pushed screen/sheet on Android).
- A **profile view** is an overlay (dialog on desktop, sheet/full-screen push on Android) reachable from friends, member dialog/popover, and message authors.
- **Community settings** is reached only from the community switcher/content header menu; dialog on desktop and pushed full screen on Android.
- **Voice connection is independent of the current view.** Once connected, the user can browse channels, Friends, and settings while staying in voice; the On Air card (desktop) / mini-bar (mobile) is the persistent proof.
- **A 1:1 call is app-modal.** The call overlay covers the shell until the call ends, declines, times out, or fails.

---

## 3. User flows

Notation: every flow lists the path, numbered behavior, and state handling. Copy shown in `"quotes"` is normative and matches §6.

### F-01 First run: create account with a registration code → automatic sign-in (Sign In fallback)

**Entry:** first launch, or the Sign In switch link "New to Vimto? Create an account with a registration code."  
**Goal:** create an account without a public sign-up path and enter the app through an immediate automatic sign-in; Sign In remains the fallback if that automatic sign-in fails.

1. App boot checks for a stored session. None exists → Sign In tab opens with the switch line "New to Vimto?" and the button/link "Create an account with a registration code."
2. User activates **Create an account with a registration code.** Create Account tab opens (desktop: centered auth card with segmented tabs; Android: same column without card). Initial focus is Registration code on desktop and the heading on touch viewports.
3. Form fields, in order:
   - **Registration code** — text input, required. Helper: "Ask the person who invited you for a code." Codes are **case-insensitive** (the server trims and compares case-insensitively); the input displays uppercase while typing (`text-transform: uppercase` plus `autoCapitalize="characters"`) in monospace with `autoComplete="off"`, `autoCorrect="off"`, and `spellCheck={false}`. Uppercase is display convenience only — lowercase input is accepted. The client trims whitespace and checks non-empty locally; it never decides validity.
   - **Username** — required, 3–32 characters matching `[a-z0-9_.]`; input is lowercased as the user types. Helper: "3–32 characters. Lowercase letters, numbers, periods, and underscores. This is how friends find you."
   - **Display name** — required, 1–64 characters. Helper: "The name shown in chats. You can change it later."
   - **Password** — required, 8–128 characters, not trimmed, masked with a show/hide icon button; helper: "At least 8 characters. Up to 128."
4. Client validates on blur and on submit. Errors appear under the field with `aria-describedby`; focus moves to the first invalid field.
5. User activates **Create Account**. Button enters loading state with label "Creating account…" and is disabled; all fields become read-only during the request.
6. **Account created (HTTP 201 `{ user }`):** the client keeps the password only in memory long enough to immediately call `POST /v1/auth/login` with the same normalized username and password. If automatic sign-in succeeds, the client stores the session as in F-02 and enters the app directly — no Sign In stop and no "Account created" notice. In Phase 1 this opens the placeholder authenticated shell; later phases continue with the F-02 bootstrap restore.
7. **Fallback — automatic sign-in fails after 201:** any partial session is cleared; the client switches to Sign In with the username prefilled and an inline success notice "Account created. Sign in to continue." On desktop initial focus lands on Password (heading on touch). The user then signs in through F-02.

| State | UI behavior / copy |
|---|---|
| Idle | CTA enabled only when required fields are non-empty; validation messages appear after blur or submit. |
| Invalid registration code (403) | Inline field error under Registration code: "That registration code isn't valid or has already been used." Form remains filled; focus returns to Registration code. |
| Username taken (409) | Inline field error under Username: "That username is already taken. Try another." plus follow-up "Already yours? Log in instead" — a text button that switches to Sign In with the normalized username prefilled. |
| Invalid username | Inline errors: "Enter a username." / "Username must be 3–32 characters." / "Use only letters, numbers, periods, and underscores." |
| Invalid display name / password | Inline errors: "Enter a display name." / "Display name must be 64 characters or fewer." / "Enter a password." / "Password must be at least 8 characters." / "Password must be 128 characters or fewer." Never clear other fields. |
| Rate limited (429) | Form-level warning alert: "Too many attempts. Try again in {seconds} seconds." (or "in a moment" when no `Retry-After` is supplied). Submit disabled with a countdown until the window ends. |
| Offline | Form-level alert: "You're offline. Connect to the internet to create your account." Fields remain filled; submit can be retried. |
| Server error | Form-level alert: "Something went wrong on our side. Try again." Focus moves to the alert; fields remain filled. |
| Loading | Spinner inside button; "Creating account…". No duplicate submissions. |
| Created, auto sign-in succeeds | Enter the authenticated shell directly; session persisted per F-02. |
| Created, auto sign-in fails | Clear partial session; switch to Sign In with username prefilled and inline success notice "Account created. Sign in to continue."; focus Password on desktop (heading on touch). |

**Rules:** Registration codes are single-use, trimmed, case-insensitive, and validated only by the server. The client's uppercase display and trimming are input convenience, never a requirement for users to type uppercase, and never a local validity decision. The screen must not disclose whether an unused code exists independently of submitting the form.

---

### F-02 Sign In → last community restored

**Entry:** launch with no session, after sign-out/session expiry, or after the registration fallback (account created but automatic sign-in failed).

1. Sign In shows **Username**, **Password** (with show/hide), the primary **Sign In** button, and the quiet switch line "New to Vimto?" with the button/link "Create an account with a registration code."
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
| Stored session rejected (401/expired) | Navigate to Sign In with banner "Your session has expired. Sign in again." Clear stale tokens. |

---

### F-03 Join a community by invite code

**Entry points:** community switcher → **Join with code** (desktop and Android) and the **No communities** empty state CTA.  
**Goal:** join an existing private community with a code supplied out of band.

1. **Join a community** dialog/sheet opens: title "Join a community", code input (auto-uppercase), helper "Enter the invite code you were given.", primary **Join**, secondary **Cancel**.
2. User types or pastes the code. Client trims whitespace, removes spaces, and uppercases.
3. User activates **Join** → button shows "Joining…"; input read-only.
4. **Success:** dialog closes; the new community appears in the community switcher and is selected; its channel list opens; toast "Joined {community name}." If the community has a default/first text channel it is opened; otherwise the channel-list empty state is shown.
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

1. Composer sits at the bottom of the text channel, placeholder "Write a message…". It auto-grows up to 6 lines on desktop / 4 lines on Android, then scrolls internally.
2. User types. The **Send** button enables only when the trimmed value is non-empty and the connection is online. Character limit is 2,000; a counter appears at 1,800.
3. **Desktop:** `Enter` sends; `Shift+Enter` inserts a newline. **Android:** the keyboard Enter inserts a newline; the visible **Send** button sends. (Hardware keyboards follow desktop behavior when the composer is focused.)
4. On send, the draft clears immediately and an optimistic message row appears with the author avatar/name, timestamp, and a muted clock/"Sending" indicator. The composer keeps focus.
5. When the server acknowledges, the row becomes authoritative (server ID/timestamp), the pending indicator disappears, and the message list stays pinned to the bottom if it was within 80 px of the bottom.
6. **Failure:** the row shows an inline error state "Not sent" with **Retry** and **Remove** actions; the composer is not restored automatically. If the failure was caused by going offline, sending is disabled until reconnect (see F-10).
7. Drafts are preserved in memory per channel while switching channels during the session. Drafts are not persisted across app restarts in v1.

| State | UI behavior / copy |
|---|---|
| Empty / whitespace | Send disabled; Enter does nothing. |
| At limit | Counter "2,000 / 2,000"; further characters blocked; pasted overflow is trimmed and helper reads "Messages can be up to 2,000 characters." |
| Slow send (> 3 s) | Pending indicator changes to "Still sending…"; Cancel is not offered in v1. |
| Send rejected | Row error "Not sent" + **Retry** / **Remove**; toast "Message wasn't sent. Try again." |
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
3. **If the channel is not open:** increment that channel's unread count (cap display at "99+") and show a dot/count on the channel row; show an aggregate dot on the community switcher badge. On the open tab's title or Android tab? No OS badge in v1; only in-app indicators.
4. **Own messages** echoed from the server are reconciled with the optimistic row and never counted as unread.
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

**Entry:** Friends tab (Android) or Friends link in the single sidebar / community switcher (desktop).

1. **Send a request:** From Friends → Add by username card (or Requests → Add Friend). User enters an exact username and activates **Add Friend**.
   - Success: inline success panel "Request sent to @{username}." with **Done**; the outgoing request appears under Requests with a "Pending" pill and **Cancel request** (the `Pending` status label is unchanged; the filter itself is called Requests).
   - Errors: "No Vimto user with that username." / "You can't add yourself." / "You're already friends with @{username}." / "You've already sent a request to @{username}." / "You can't send a request to this user." (blocked relationship; no further detail).
2. **Receive a request:** real-time event updates the Requests count pill on the Friends filter to the number of incoming requests. The recipient opens Friends → Requests and sees a **FriendRequestItem** with avatar, display name, `@username`, "Wants to be friends", and **Accept** / **Decline** buttons.
3. Recipient activates **Accept**. Button shows a busy state; on success the request row is removed, the user appears in the Friends list immediately (Online/Offline group), and both users get a toast/notification state: recipient "You and @{username} are now friends."; requester's list updates live and shows the new friend. If the requester is offline, the change is present on next launch.
4. Recipient activates **Decline**: row is removed optimistically with an undo-free confirm not required; toast "Request declined." The sender is not shown a decline notice; the outgoing request disappears from their Requests list the next time it syncs. No reason is ever requested.
5. **Cancel outgoing request:** removes the row after success; toast "Request canceled."
6. **Block:** From a friend row's Remove/"..." actions or a user profile, choose **Block**. Confirmation dialog: "Block @{username}? They won't be able to send you friend requests or call you. This also removes your friendship." Buttons **Cancel** / **Block**. On success, remove from Friends and Pending, add to Blocked, toast "Blocked @{username}." Blocked users cannot be called, request friends, or have pending requests. **Unblock** appears in Blocked with confirmation-free action + toast "Unblocked @{username}." Unblocking does not restore friendship.

| State | UI behavior / copy |
|---|---|
| Friends list empty | See §6.3. |
| Requests list empty | "No pending requests" / "Friend requests you send or receive will show up here." |
| Incoming request while viewing Pending | Row animates in without disturbing focus; screen reader announces "New friend request from {display name}." |
| Accept fails (user already blocked / request gone) | Row removed with toast "That request is no longer available." |
| Offline | Lists render from last known state read-only; Accept/Decline/Block/Add disabled with "You're offline. Reconnect to manage friends." |
| Same user accepts from another client | Real-time update reconciles both lists; no duplicate rows. |

---

### F-07 Join a voice channel

**Core consent rule:** opening a community, opening the sidebar channel list, or selecting a voice room **never** requests microphone permission and **never** activates the microphone. Only activating the labelled **Join {room}** CTA (e.g. **Join Lounge**) does.

1. User opens a community. The single sidebar lists plain text and voice rows (no rail, no all-caps headers). Voice rows show a small mic/volume glyph and, if occupied, a mono participant count; stacked avatars live in the On Air card.
2. User selects a voice channel (e.g. `Lounge`). The content area shows the voice room view: room name, the short explanation "Join to talk. Your microphone is only used while you're connected.", participant roster rows (or the empty state), and the primary CTA **Join {room}** (e.g. **Join Lounge**; compact `Join` in the On Air card). If the user is already in another voice channel, the CTA reads **Switch here** and a caption says "You're connected to {current channel}."
3. User activates **Join {room}** (e.g. **Join Lounge**).
   - **First time on this device:** the OS/browser permission prompt for microphone access appears. The button enters a "Requesting microphone access…" state; a polite live region announces the same.
   - **If permission is already granted for this app session:** skip the prompt and go directly to "Connecting…".
4. **Allowed → connecting:** button/status shows "Connecting…"; a cancel option (**Cancel**) is available until connected. On success the On Air card (desktop) / mini-bar (Android) appears, the room's participants update, and the user's presence changes to "In voice" for that channel. The mic becomes live. The user remains in the voice channel view by default.
5. **Denied or unavailable:** see the table below. The user is not connected and no retry loop runs automatically.
6. **Be in voice while browsing:** once connected, selecting a text channel (or Friends) does not disconnect voice. The On Air card in the sidebar (desktop) or mini-bar (Android) stays visible with room name and participant count. No elapsed timer is shown for voice rooms (timer is reserved for the active call screen). The current channel's participant count updates live.
7. **Mute / Deafen (local only):**
   - **Mute** stops transmitting the microphone; the button label/tooltip becomes "Unmute" and the local UI shows "You are muted". Other participants see a muted icon next to the user's tile, which reflects the transmitted audio state but does **not** change the user's presence label (still "In voice").
   - **Deafen** stops receiving all remote audio and also mutes the microphone. While deafened, the mic control shows muted and is disabled; tooltip: "Undeafen to change your microphone." Turning deafen off restores the microphone's previous mute state.
   - Mute/deafen reset to unmuted when the user fully disconnects from voice or restarts the app. They are never persisted as presence.
8. **Switch channels:** while connected to `General`, selecting `Lounge` shows **Switch here**. Activating it keeps microphone permission, shows "Connecting…", leaves `General`, joins `Lounge`, and shows a toast "Switched to Lounge." The voice bar updates to the new channel. If the switch fails, the user returns to "Reconnecting…" for the original channel (or disconnected with an error if the original is gone).
9. **Leave voice:** activating **Leave** in the voice room controls (sidebar/stage) ends audio capture immediately, removes the user from the room, removes the On Air card/mini-bar, and shows a brief toast "Left {channel}." The button's accessible name is "Leave {channel}"; the visible label is `Leave` (carmine). **Leave community** is reserved for leaving a community.

| State | UI behavior / copy |
|---|---|
| Viewing voice room, not connected | CTA **Join {room}** (e.g. **Join Lounge**). No permission prompt has occurred. Participants visible with mute/speaking indicators. |
| Requesting permission | Button disabled, label "Requesting microphone access…". System prompt may cover the app. |
| Permission denied | Inline alert replacing the CTA area: "Microphone access is blocked. Allow microphone access in your device settings, then try again." Actions: **Try again**, **Learn how** (opens platform help text). On Android, if permanently denied, the primary action becomes **Open settings** (opens app settings) where available. |
| No microphone found | Alert: "We couldn't find a microphone. Connect one and try again." **Try again**. |
| Connecting | Button/status "Connecting…"; **Cancel** available. Cancel returns to disconnected state with copy "Voice connection canceled." |
| Connected | On Air card/mini-bar visible. Roster rows show 2 px success speaking ring + `Speaking` label. CTA in other rooms reads **Switch here**. |
| Reconnecting | On Air card/mini-bar status "Reconnecting voice…" with subtle progress; mic transmission paused; controls remain visible; **Leave** still works. Retry for up to 15 seconds, then show "Voice disconnected" alert with **Reconnect** and **Dismiss**. |
| Channel deleted/inaccessible while connected | Force disconnect; toast "This voice channel is no longer available." Return to channel list. |
| Other voice channel full/unavailable | Error beside CTA: "Couldn't join {channel}. Try again." |

**Presence rule:** while connected, the user is "In voice" only for other users' presence displays. Mute and deafen show as icons on participant tiles, not as a different presence state. A user can be "In voice" in exactly one channel at a time.

---

### F-08 One-to-one voice call

**Entry points:** Voice/Video action on a friend row, on a friend's profile, or profile opened from the member dialog. Calls are available between friends only; the server enforces this.  
**Goal:** ring, accept/decline, and an explicit in-call overlay with mic mute and End Call.

**Caller**
1. Caller activates **Voice** / **Call** (accessible name "Call {display name}") on a friend row/profile. The call overlay opens immediately in **outgoing ringing** state on the dark stage: friend's avatar, `@username`, "Calling {display name}…", status changes to "Ringing…" once the server confirms delivery, and a single **Cancel** button.
2. Microphone permission: if not already granted, the app requests it when calling starts. If denied: overlay closes (or shows) error "Microphone access is blocked. Allow microphone access in your device settings, then try again." Actions **Try again** / **Close**. No call is placed.
3. Ringing continues for **30 seconds**. If no answer: state "No answer", overlay auto-dismisses after 2 seconds (or immediately on **Close**).
4. If the callee declines: status "Call declined", auto-dismiss after 2 seconds / **Close**.
5. If callee is busy, offline, or unavailable: "Unavailable" / "@name is offline." Do not ring offline users. Auto-dismiss per above.
6. Callee accepts → active voice call (below).

**Callee**
1. Incoming call overlay appears over the entire app with the caller's avatar, display name, `@username`, "Incoming voice call", and two large buttons: **Decline** (danger) and **Accept** (carmine primary).
2. A looping ringtone plays (if sound enabled) and Android may use the in-app overlay + optional vibration; the overlay is the primary signal, not the sound.
3. **Accept** requests microphone permission if needed, then joins the call. If permission is denied, show the permission alert; the caller sees "Call declined" (not a silent hang). **Decline** ends ringing immediately and sends a decline.
4. The incoming ring times out after **30 seconds** with no answer: overlay dismisses and the caller sees "No answer". If the app is backgrounded, no push rings in v1; the incoming overlay is shown only while the app is open.

**Active voice call (both parties)**
1. Overlay shows a large remote tile (avatar/initials, display name, speaking ring when audio is detected), call state "Connected", an elapsed duration timer (mm:ss, starting at 00:01 when both are connected), and controls: **Mute microphone** (neutral circular toggle), **End Call** (carmine pill, labelled "End Call"; compact mobile `End` with accessible name "End Call"). A camera button is not shown for voice calls.
2. The user is marked "In a call" for presence; no channel or counterpart name is disclosed to other users.
3. Ending or connection loss closes the overlay and returns to the previous screen, preserving scroll position.

| State | Exception / copy |
|---|---|
| Callee already in a call | Caller sees "Unavailable" and helper "@{name} is on another call." |
| Caller cancels before answer | Callee overlay dismisses; toast "Missed call from {display name}." |
| Ring tone failure | Overlay still appears; no blocking error. |
| Active call connection drops | Overlay status "Reconnecting call…" with **End Call**; retry for up to 10 seconds, then "Call ended — connection lost." and dismiss. |
| Remote hangs up | Overlay status "{Name} ended the call." and auto-dismiss after 1.5 seconds. |
| Microphone muted | Button turns to "Unmute microphone"; local status label "You are muted"; remote tile shows muted icon. |

**Terminology:** **Accept**, **Decline**, **Cancel** (while outgoing), and **End Call** (while active; compact mobile label `End`). "Leave" is used for voice rooms only and never for calls. Escape/Back does not end or decline a call in v1 (prevents accidental hang-ups); call controls are explicit buttons.

---

### F-09 One-to-one video call

Same ring/accept/decline/timeout flow as F-08, with these differences:

1. **Starting:** caller activates **Video** / **Video call** (accessible name "Video call {display name}"). Starting a video call is the explicit consent action for microphone **and** camera; the app requests both permissions after the button press, not on app open.
2. **Permission handling:**
   - Microphone denied → as in F-08; call is not placed.
   - Camera denied or unavailable while microphone is allowed → show a non-blocking alert before/inside the call: "Camera access is blocked. You can continue with voice only, or allow camera access and try again." Actions **Continue voice only** / **Try again**. If the caller continues, the call proceeds as a video call UI with the local camera off; the callee sees the caller's avatar/initials tile.
3. **Incoming video call:** overlay copy "Incoming video call". **Accept** requests microphone and camera permissions (if not already granted). If camera is denied, the callee can still accept with **Continue voice only**; if microphone is denied, accept fails with the mic-permission alert and the caller sees "Call declined".
4. **Active video call overlay:**
   - Main area: remote video tile filling the overlay (letterboxed with `object-fit: cover`), with a functional neutral ink scrim behind the top header/bottom controls for legibility (no decorative or colored gradients). If the remote camera is off, the tile shows the remote avatar/initials on a dark neutral stage surface with copy "{Name}'s camera is off".
   - Local self-view inset (mirrored, ~120 px desktop / 96 px Android, top-right) shows the local camera or, if off, "Camera off" placeholder. Self-view is decorative for screen readers (`aria-hidden`), because the camera toggle conveys state.
   - Top/overlay header: remote display name, call state, elapsed timer.
   - Bottom control cluster: **Mute microphone** (toggle, `aria-pressed` = muted; shows "You are muted" status when muted), **Camera** (toggle, `aria-pressed` = camera on; shows "Camera off" status and a VideoOff slash when off; desktop tooltip describes the next action "Turn camera off" / "Turn camera on"), **End Call** (carmine primary pill with PhoneOff icon + label, prominent; compact mobile `End`). Mute/Camera controls use neutral stage surfaces (never error/carmine); controls use ≥48 px targets on Android and 48–52 px on desktop.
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
| **Session expired** | Server rejects refresh/auth. | Modal dialog: "Your session has expired. Sign in again." with **Sign In**. | Only sign in. Local drafts are discarded after confirmation; no draft survives sign-out in v1. |

**Detailed behavior**

1. **Detection:** socket close begins a reconnecting state after a short grace period (avoid flashing the banner on transient blips under ~1.5 s). Explicit offline events show Offline immediately. Android app background/resume revalidates connectivity and refetches live state.
2. **Read-only mode while offline:**
   - Composer disabled with helper "You're offline. Reconnect to send messages."
   - Join {room}, Switch here, call buttons, friend actions, invite management, channel management, and message delete are disabled. Helpers/tooltips: "You're offline. Reconnect to continue." or a context-specific variant from §6.4.
   - Cached presence must not look live: mark the presence area as stale with banner copy, and hide "Online" dots in favor of a neutral "Unknown while offline" styling? Simpler and less confusing: presence dots are dimmed and show a neutral hollow style while offline, with an accessible label "Presence unavailable while offline". This avoids showing friends as online when the data may be stale.
3. **Sending:** v1 has **no offline outbox**. A failed in-flight message remains as a "Not sent" row with **Retry** / **Remove**, available once back online. Pressing Retry re-submits with an idempotency key so reconnects cannot duplicate it.
4. **Reconnect sequence:** reconnect socket → resubscribe to current community/channel/friends/presence events → refetch open channel's latest messages and reconcile pending sends → refresh unread counts, voice participants, presence, and pending friend requests → render "Back online." toast. If refetch fails, show an inline error in the content area with **Retry** and keep the banner "Reconnecting…".
5. **Voice while offline/reconnecting:**
   - On network loss, the On Air card/mini-bar shows "Reconnecting voice…", pauses mic transmission, keeps controls usable (Leave always works). Retries for up to 15 seconds.
   - If reconnected within 15 seconds, the user resumes in the same channel (mute/deafen states preserved) and the On Air card/mini-bar returns to normal.
   - After 15 seconds, leave the room, remove the On Air card/mini-bar, and show alert/dialog "Voice disconnected. Check your connection and try again." with **Reconnect** (rejoins the last voice channel, requiring consent action again) and **Dismiss**. If the app is offline, **Reconnect** is disabled with helper "You're offline."
6. **Calls while offline/reconnecting:** active call overlay shows "Reconnecting call…" and remains on top with **End Call**. If not restored within 10 seconds, the call ends ("Call ended — connection lost.") and the overlay dismisses. No automatic redial.
7. **App resume (Android/Windows):** on foreground, trigger an immediate connection check and refresh the current view; if the OS suspended the socket, show "Reconnecting…" briefly rather than stale "Online" state.
8. **Offline launch:** if a session exists but bootstrap data cannot be fetched and no cached shell exists, show a full-screen state: offline icon, "You're offline", "Messages will be available when you reconnect." + **Retry**; do not sign the user out. If cached shell exists, open it read-only with the offline banner.

---

## 4. Responsive layout rules

### 4.1 Breakpoints

| Name | Width | Primary devices | Shell behavior |
|---|---|---|---|
| **Mobile** | `< 768 px` | Android phones (portrait and most landscape) | Single pane push/pop navigation, 56 px top bar + drawer navigation, bottom sheets, composer dock, mini voice bar. |
| **Compact desktop** | `768–1023 px` | Narrow Windows window; small tablets in landscape | Single sidebar becomes an overlay drawer over the content; member list popover/dialog; centered stream; no rail. |
| **Desktop** | `≥ 1024 px` | Windows PC default (target 1280×800+) | Single 256 px sidebar + flexible canvas with centered `max-w-3xl` chat / `max-w-4xl` Friends stream; voice room roster sidebar 256 px; dark call stage. |

**Phone-landscape guard:** when `(pointer: coarse)` and viewport height `< 480 px`, use the mobile single-pane layout even if width is 768–1023 px.

**Windows window minimum:** compact layout is supported down to 768×600. Below 768 px the React UI falls back to the mobile layout; this is a graceful degradation, not a supported desktop target.

### 4.2 Desktop (≥1024 px)

- **Single sidebar (256 px):** fixed `surface-low` column with right 1 px `outline-variant` hairline; padding 12 px; flex column with top block and bottom block. **Top:** CommunitySwitcher (28 px badge + community name + chevron; Friends link/trigger alongside); then plain channel rows (`general`, `match-clips`, `patch-notes` text; `lounge` voice row with small 16 px mic/volume glyph and mono count on the right). No server icon rail, no `#` hash prefixes, no numbered rows, no all-caps group headers (omit `TEXT CHANNELS`/`VOICE CHANNELS` in the compact sidebar; if group labels are required for long lists, use quiet sentence-case `--type-body-sm`, never uppercase tracked). **Bottom:** On Air card (when a voice room is active/occupied in export: success dot + room name + mono `2 in room`, overlapping 24 px avatars, carmine `Join`; when self connected: state + `Leave`) and quiet self row (28 px avatar + username + Meet V mark 20 px + `Vimto` wordmark 15 px).
- **Content header:** 24 px horizontal / 16 px vertical padding, 1 px bottom hairline; left: channel name `general` in `--type-title-lg` (Instrument Sans, sentence case, no `#` prefix) with short topic `Matchmaking, custom lobbies, and daily sets` in `--type-body-sm` muted below; right: member avatar-stack popover trigger (24 px overlapping avatars + mono count, opens Member list dialog/popover — not a permanent column) and Search button (`Search` + mono `⌘K`). Friends header: active filter name (`Online`) + count line (`2 friends available right now`). Voice room header uses roster sidebar + stage.
- **Content body:** chat stream and composer centered at `min(100%, 768px)` with 24 px horizontal/vertical padding; Friends content centered at `min(100%, 896px)` (768 px acceptable if matching export mock) with 24 px padding. Message list/voice stage scroll independently; composer stays at the bottom of the text channel view inside the same centered column. Empty selection / empty channel use centered `EmptyState`.
- **Member list:** not docked. Trigger in channel header opens a 420 px dialog/popover (or 320 px anchored panel) listing members grouped Owner/Admin/Member, ordered by presence then display name. Closes via X, Esc, outside click; focus returns to trigger. Hidden in Friends/settings.
- **Voice room:** roster-first 256 px sidebar (`--voice-roster-bg`) + flex stage. Header row: success dot + room name (`lounge`) + right-aligned mono timer or status; roster rows (`surface-high` rounded 12 px for active speaker, transparent otherwise) with 32–40 px avatars, 2 px success speaking ring + `Speaking`/`Listening`/`Muted` labels; quiet bottom control box with Mute/Deafen square ghost controls and carmine `Leave` button. Main stage shows not-connected explainer + `Join {room}` / `Switch here`, or connected call/stage content. No full-width bottom voice bar in the export shell; persistent presence across other screens is the sidebar On Air card.
- **Overlays:** dialogs centered with ≥48 px viewport margin, scrim (no blur), focus trapped; menus/popovers overlay without resizing layout; call overlay full-viewport dark stage. Window never scrolls in shell; sidebar, stream, and dialogs own their scroll.
- **Auth (≥768 px):** centered `max-w-md` card (448 px) on canvas; no poster split, no watermark. Phase 1 placeholder shell uses centered cards (see A1–A3 / 1.2).

### 4.3 Compact desktop (768–1023 px)

- Sidebar collapses into a 256 px **overlay drawer** (`--z-overlay`, scrim), closed by default; a `Menu` IconButton in the content header opens it. Focus moves into the drawer and is trapped; Esc/outside close returns focus to the trigger. State persists for the window session.
- Content area remains at least 360 px wide; centered `max-w-3xl`/`max-w-4xl` columns keep 16–24 px horizontal padding; header padding 16 px.
- On Air card and self row live inside the drawer; a compact voice status strip/button may appear in the header while connected (opens voice screen/sheet).
- Member list and friend profile use centered dialogs/popovers; auth card stays 448 px max; settings/community dialogs max 92vw.
- Composer, modals, tooltips and menus behave as desktop; bottom sheets are not used (except touch tablets use ≥44 px targets).

### 4.4 Android mobile (<768 px)

- **Single pane + stack navigation.** Screens push from the right (reduced motion: simple fade) and pop back. No split view.
- **Top bar (56 px + top safe-area inset):** `surface-low`, 1 px bottom hairline. Chat: 44 px `Menu` IconButton (opens sidebar drawer) + title column (`general` in `--type-title-md` + `Brawlhalla` in `--type-body-sm` muted); right avatar-stack member pill (`SG KE 4`) + Search IconButton. Friends: `Menu` + title `Friends`; below it the horizontal filter strip `People / Online / Requests / Blocked` with 2 px carmine active underline. Voice room: success dot + `lounge` + mono timer + compact carmine `Leave` button. Root/drawer navigation replaces a separate community rail; if a bottom tab bar is used as a fallback shell, it is 56 px + inset with icon+text, active carmine indicator, never a pill container.
- **Sidebar drawer:** same 256 px sidebar content (CommunitySwitcher with Join with code/Friends/Profile/Settings/Sign out, channel rows or Friends filters, On Air card/Join, self row + Meet V mark/wordmark) in an overlay drawer with scrim, focus trap, Back/Esc close.
- **Chat screen:** 56 px top bar; message stream scrolls beneath, full width with 16 px padding, mono timestamps always visible; composer card fixed above keyboard/bottom inset (textarea 16 px text + quiet tool row + carmine `Send` ≥44 px). Long-press (~500 ms) or visible More button opens a bottom action sheet: View profile, Copy text, Delete message (own, error tone + Trash2 icon).
- **Voice room screen:** top bar as above; scrolling participant cards (`surface-low`, 12 px radius, hairline, 40 px avatar with speaking ring + name/status); bottom fixed controls (`surface-low`, top hairline, safe-area bottom) with 44 px circular Mute/Deafen (and Camera for video calls) + carmine `Leave`/`End` pill. Mini voice bar while browsing other screens: 44–56 px strip docked above bottom safe-edge/tab area: left expand button (`lounge · 2 in room` with success dot) opens expanded sheet with participant rows + large controls; right 44 px Mute/Deafen/Leave buttons; Back/Esc closes sheet without leaving voice.
- **Friends screen:** filter strip under top bar; Add-by-username card (16 px padding; `@username` mono input + carmine `Add` button with accessible name `Add Friend`); flat divided rows with 36 px avatars + presence dot + name + mono `@username`; right text actions `Voice` and `Video` (≥44 px targets); tap identity opens profile sheet. Requests show Accept/Decline; Blocked shows Unblock.
- **Call overlay mobile:** fills screen including behind status/navigation bars (dark stage `#111110`), controls respect safe-area insets; header with peer name + `1:1 Call · 04:18` / `HD Video` pill; PiP self-view 120 px wide aspect 3/4; bottom bar with 44 px circular Mute/Camera + carmine `End` pill (accessible name `End Call`).
- **TalkBack / screen reader order on pushed screens:** top bar (Back/Menu, title, actions) → filters/content → bottom voice mini-bar/bottom controls (if present) → system nav.
- **Long-press:** message actions bottom sheet after ~500 ms with press feedback; visible `More` button always present so long-press is never the only way.
- **Hardware keyboard / larger screens (foldables, tablets):** at widths ≥768 px the compact/desktop layouts apply; touch targets stay ≥44 px even when desktop layout is used with touch input.

### 4.5 Touch targets, safe areas, and keyboard

- **Touch targets:** all interactive controls on Android are at least **44×44 CSS px**, with at least 8 px separation between adjacent targets. Visual icons may be 20–24 px inside larger hit areas. Dense desktop icon buttons are 32×32 px minimum; primary controls 40–48 px.
- **Safe-area insets:** apply `env(safe-area-inset-top)` to top bars, drawers and auth screens, `env(safe-area-inset-bottom)` to drawers, bottom sheets, composer, mini-bar and call controls, and left/right insets to landscape content. Background colors extend edge-to-edge behind system bars; interactive content never overlaps notches, cutouts, or gesture bars.
- **Viewport height:** use dynamic viewport units (`100dvh`) and the visible viewport when the keyboard is open. Composer and latest message remain visible above the keyboard; fixed bottom bars hide while the soft keyboard is open except the composer.
- **Android Back behavior:**
  1. Close open menu/popover/tooltip.
  2. Close open dialog/bottom sheet/sidebar drawer (for confirm dialog, Back = Cancel).
  3. Pop the current pushed screen.
  4. On a root screen, move the app to background (system default); if a drawer/sheet is open, step 2 handles it.
  5. During an incoming or active call, Back is ignored; only explicit call buttons change call state. During outgoing ringing, Back cancels the call (same as **Cancel**).
  6. During voice connected with the expanded sheet/drawer closed, Back navigates away from the current screen but never leaves voice.
- **Text input:** inputs use ≥16 px text on Android to avoid automatic zoom; appropriate keyboard types; autocorrect/spellcheck disabled for username and invite-code fields.
- **Orientation:** portrait primary; landscape works in single-pane mode with voice controls reachable; sheets respect top/bottom insets.

---

## 5. Screen-by-screen inventory

Each screen lists purpose, key components, states, and screen-specific copy not already covered in §3 or §6. Components are defined in `COMPONENTS.md`.

| ID | Screen | Purpose | Entry |
|---|---|---|---|
| A1 | Bootstrap / Splash | Restore session and route to Auth or Main. | App launch. |
| A2 | Sign In | Authenticate an existing account. | Signed out, session expired, account-created fallback. |
| A3 | Create Account | Create an account using a registration code (auto-signs in on 201; Sign In fallback). | Sign In → "Create an account with a registration code." |
| M1 | Workspace / Communities | Switch communities, browse channels, enter channels, join another community. | App shell / community switcher. |
| M2 | Text channel | Read and send messages. | Channel selection. |
| M3 | Voice room | See participants and join/switch/leave voice. | Voice channel selection. |
| M4 | Friends | Manage friends, requests, blocked users; start calls. | Friends link in sidebar/community switcher/top bar. |
| M5 | User profile | View a user's profile and act (call, friend, block). | Avatar/name in friends, messages, member dialog. |
| M6 | Settings / You | Edit profile, view account, see audio/video and notification placeholders. Phase 1 ships compact Profile editor + footer health line; tabs and other sections future. | Sidebar self row / community switcher; Phase 1 shell card. |
| M7 | Community settings | Manage invite code, members/roles, channels; owner can delete community. | Community switcher/header menu → Community settings (owner/admin only). |
| O1 | Join community dialog | Enter a community invite code. | Community switcher `Join with code`, No communities empty state. |
| O2 | Call overlay | Ring and conduct 1:1 voice/video calls. | Friend row/profile call actions; incoming call event. |

### A1 — Bootstrap / Splash (Modern Cordial)

- **Purpose:** avoid flashing Sign In when a valid session exists; calm startup.
- **Layout:** full-viewport `--color-bg` canvas (`#111110` dark / `#FDFDFC` light), centered column: **Meet V mark + `Vimto` lockup** (32–48 px mark + 26–34 px Instrument Sans 800 wordmark, 12–14 px gap; mark decorative, accessible name "Vimto"), tagline "Private communication, without the bloat." in `--type-body-sm` muted, quiet loading spinner (`LoaderCircle` 16–20 px `--color-accent` or neutral; static under reduced motion), and status text "Restoring your session…" in `--type-body-sm` muted. No card, no poster, no seal/measure, no motif grid. Safe-area padding on Android.
- **Components:** `MeetVMark`, `Wordmark`/`Lockup`, status text, spinner.
- **States:**
  - Loading: quiet progress; max 3 seconds before inline notice "Taking longer than expected…" with **Retry** secondary/ghost button (never stuck forever).
  - No session → Sign In card (A2).
  - Valid session → future Main shell (F-02); Phase 1 authenticated placeholder shell.
  - Session invalid → Sign In card with expiry notice "Your session has expired. Sign in again."
  - Offline with no cache → future full-screen offline state (§3 F-10 step 8), flat ErrorState.
- **Phase 1 health check (`GET /healthz`):** appears as a small secondary footer line in the authenticated shell: `Server: checking…` while probing, `Server: connected` plus app name/version when healthy, `Server: unreachable` with a **Retry** ghost button when not. Uses `--type-mono` muted with status icon; never a primary CTA and never blocks Sign In/Create Account. Auth/splash screens do not block on health.

### A2 — Sign In (Modern Cordial auth card)

- **Purpose:** sign in; first-run discovery of account creation.
- **Layout:** desktop/tablet ≥768 px — full-viewport canvas `--color-bg`, centered `max-w-md` card (`--auth-card-max-w` 448 px, `--auth-card-bg` `surface-low`, 1 px `--auth-card-border` hairline, 16 px radius, 24 px padding, flex column gap 16 px, flat no shadow). Header centered: **Meet V mark 48 px + `Vimto` wordmark 34 px** Instrument Sans 800 (gap 14 px), heading "Welcome back" in `--type-title-lg` 18/24 600, subcopy "Sign in to your communities and friends" in `--type-body-sm` muted. Then segmented tablist `Sign In | Create Account` (4 px track padding, `surface` track, 8 px outer radius, 6–full px item radius, selected `surface-highest`/`on-surface`, unselected `on-surface-variant`), form fields `Username` and `Password` (label 14/20 600, control `surface-lowest`, 8 px radius, accessible 1 px `--color-outline` border, 12 px/8 px padding, 15/22 text; Password has trailing show/hide IconButton; helper/notice as needed), full-width carmine **Sign In** button (14/20 600, 8 px radius, 44–48 px height, white text; loading `Signing in…`), and quiet text line "New to Vimto?" / "Create an account with a registration code." that activates the Create Account tab. No "Remember me", no poster split, no seal/watermark.
  **Android <768 px:** same column without card background/border, page padding 16 px + safe areas, vertically centred, lockup 32 px mark + 26 px wordmark (gap 12 px), buttons 48 px full width; starts within first viewport; vertical scroll only.
- **Key components:** `Lockup` (MeetVMark + Wordmark), `Tabs` segmented, `TextField` (Username, Password with reveal), primary `Button`, quiet switch link, inline notice bands, optional browser-preview note.
- **States:** idle, field errors (error icon + message + error border, `aria-invalid` + `aria-describedby`), submitting (fields read-only, spinner + `Signing in…`), 401 "Incorrect username or password." focusing Password, 429 countdown-disabled warning alert, offline "You're offline. Connect to the internet to sign in.", server unreachable "Can't reach Vimto right now. Try again in a moment.", inline notices: "Signed out.", "Your session has expired. Sign in again.", fallback success "Account created. Sign in to continue." Browser-preview note below card (non-Tauri only): "Browser preview: sign-in works, but your session ends when you reload this page." in muted `--type-body-sm`/mono with Info icon, max 46ch.
- **Copy:** heading "Welcome back"; subcopy "Sign in to your communities and friends"; labels **Username** / **Password**; button **Sign In** / "Signing in…"; tab **Create Account**; switch "New to Vimto?" → "Create an account with a registration code." No "Log in" label. Initial focus: Username on desktop (Password when username prefilled from fallback); heading on touch viewports.

### A3 — Create Account (Modern Cordial auth card)

- **Purpose:** create an account only with a valid registration code.
- **Layout:** same auth card/lockup/tabs as A2 with **Create Account** tab selected. Heading "Create your account" in `--type-title-lg`; subcopy "Vimto is invite-only. You'll need a registration code to join." in `--type-body-sm` muted. Fields in order (all labels visible above, 8 px radius, `surface-lowest`, outline border; helpers below in `--type-body-sm`):
  1. **Registration code** — mono (`--type-mono`), uppercase display for convenience, `autoComplete="off"`, `autoCapitalize="characters"`, `autoCorrect="off"`, `spellCheck={false}`; helper "Ask the person who invited you for a code." (Export mock labels this generic "Invite Code (new accounts)" and shows it on the same form; product rule keeps it only on Create Account and calls it Registration code — see report note.)
  2. **Username** — lowercased while typing, 3–32 `[a-z0-9_.]`, helper "3–32 characters. Lowercase letters, numbers, periods, and underscores. This is how friends find you."
  3. **Display name** — 1–64, helper "The name shown in chats. You can change it later."
  4. **Password** — 8–128 with show/hide IconButton, helper "At least 8 characters. Up to 128."
  Full-width carmine primary **Create Account** (`Creating account…`), quiet switch line "Already have an account?" → **Sign In** (switches tab). Duplicate-username state adds follow-up text link "Already yours? Log in instead" under Username (switches to Sign In tab with username prefilled).
- **States:** idle, validation errors, submitting, 403 invalid code "That registration code isn't valid or has already been used.", 409 username taken (with "Log in instead"), 429 countdown warning band, offline "You're offline. Connect to the internet to create your account.", server error "Something went wrong on our side. Try again." On 201 the client signs in automatically with the same credentials and enters the app; only if automatic sign-in fails does it switch to Sign In with username prefilled, success notice "Account created. Sign in to continue.", and Password focused desktop (heading touch). Field errors and copy table per F-01. Initial focus on Registration code desktop; heading on touch.
- **Copy:** heading "Create your account"; subcopy "Vimto is invite-only. You'll need a registration code to join."; helper strings above; button "Create Account" / "Creating account…"; switch "Already have an account?" → "Sign In". Registration codes are case-insensitive; uppercase display is convenience only. `autoComplete`: Registration code off; Username `username`; Display name `nickname`; Password `new-password`.

### M1 — Workspace / Communities

- **Purpose:** switch communities, browse channels, enter channels, join another community.
- **Desktop/compact:** single 256 px sidebar is the channel list: community switcher header (28 px monogram badge + community name + chevron; menu holds community list, **Join with code**, **Friends**, **Profile/Settings**, **Sign out**); plain channel rows (no icon/number for text; small voice glyph + mono count for voice) with active row `surface-highest` + 6 px carmine dot + `--type-label`, inactive `--type-body` `on-surface-variant`; unread 8 px carmine dot with accessible "Unread"; On Air card when a voice room is active (success dot + room name + mono `2 in room`, overlapping 24 px avatars, carmine `Join`/connected state); footer self row (28 px avatar + username + 20 px Meet V mark + 15 px `Vimto` wordmark). Content shows selected channel or centered EmptyState "Pick a channel"; no communities shows No communities empty state. No server rail.
- **Android Communities root:** top bar with community name/switcher; sidebar drawer (or root screen) lists plain channel rows with active/unread dots and voice count/stacked avatars; footer self row + mark; community switcher sheet includes **Join with code**, Friends, Profile/Settings, Sign out. Tapping a text channel pushes Chat; tapping voice pushes voice room.
- **Key components:** `CommunitySwitcher`, `ChannelRow`, `OnAirCard`, `SidebarFooter`, `Avatar` stack, `EmptyState` (Lucide icon + Instrument Sans, no seal), `ErrorState`, `ConnectionBanner`.
- **States:**
  - Loading: skeleton sidebar rows (6 channel rows + header/footer blocks, static tonal bars, `aria-busy`).
  - Empty (no communities): "No communities yet" / "Have an invite code? Join a private community to start chatting." / **Join with code** (no secondary rail hint on desktop; switcher also exposes it).
  - Empty community (no channels): "No channels yet" / "An owner or admin hasn't created channels yet. Check back soon."
  - Empty selection (desktop): "Pick a channel" / "Choose a text or voice channel from the sidebar, or open Friends to see who's around."
  - Error: `ErrorState` "We couldn't load this community." / **Try again**.
  - Offline: cached list read-only + connection banner; **Join with code** disabled with helper "You're offline. Reconnect to continue."
  - Long content: sidebar channel list scrolls; community switcher menu scrolls if many communities; long names truncate with ellipsis and expose full name via accessible name/title; switcher menu wraps names two lines.
- **Unread/voice indicators:** unread = 8 px carmine dot (and count when available, cap 99+) plus accessible unread text; voice rows show voice glyph, name and mono count/stacked avatars; accessible label e.g., "lounge, voice channel, 2 people connected". No role-coloured usernames or decorative numbering.

### M2 — Text channel

- **Purpose:** read history and exchange real-time messages.
- **Modern Cordial message stream:** content header (padding 24/16, bottom hairline) shows channel name `general` in Instrument Sans `--type-title-lg` (18/24 600, sentence case, **no `#` prefix / no numbered overline**) with topic in `--type-body-sm` muted below; right side has member avatar-stack pill (24 px overlapping avatars + mono count, opens Member list dialog/popover) and Search button (`Search` + mono `⌘K`). Centered stream `max-w-3xl` (768 px) with 24 px padding; messages are flat editorial rows on canvas: 32 px circular avatar (`surface-highest`, initials `--type-label-sm` 600), 12 px gap, author display name `--type-title-md` (neutral colour, never role-coloured), mono timestamp `18:04` right-aligned on the author baseline (opacity 0 until row hover/focus desktop; always visible mobile), 15/22 body `--type-body`; no bubbles, no cards, no ledger margins, no captions/role paint. Hover/focus reveals quiet Copy/More action IconButtons (28 px desktop / 44 touch; More always keyboard-reachable; long-press/More sheet mobile). Optional quiet day divider (1 px hairline + sentence-case `Today`/`Yesterday`/date in `--type-body-sm`, no uppercase mono chip); tombstone = muted row with Trash2 icon + "This message was deleted."; typing = three 4 px muted dots + "Jo is typing…" in `--type-body-sm`; new-message pill button floating bottom-center (`New messages` + ArrowDown, surface-high, hairline, full radius). Composer at bottom of the centered column: rounded 12 px `surface-low` card, hairline, padding 12 px, auto-growing textarea placeholder `Write a message…` (`--type-body`), bottom tool row with divider hairline and right-aligned carmine `Send` button (8 px radius, compact height 32–36 desktop / 44 touch). No floating pill input, no paper slip `TO:` header.
- **Key components:** content header (`general`, topic, avatar-stack member popover, Search `⌘K`), `MessageRow` list, optional `DateDivider`, `TypingIndicator`, tombstone state, `NewMessagesButton`, `MessageComposer`, `ConnectionBanner`, MemberList dialog/popover, profile dialog trigger on avatars/names.
- **States:**
  - Loading history: static skeleton rows (6 avatar+line blocks) with `aria-busy`; header already visible.
  - Empty channel: centered `EmptyState` at top of message area: "This is the start of #general." / "Say hello — your first message will appear here." (text) — no CTA, composer active.
  - Loaded: messages grouped by author within 7 minutes and by day; optional quiet date dividers at day boundaries; grouped messages omit avatar/name but preserve time/actions.
  - Long history/pagination: oldest loaded reached → "Beginning of #general"; loading older shows top progress indicator; scroll anchoring keeps viewport stable when prepending.
  - New messages while scrolled up: floating "New messages" button with down arrow; optional "New" rule before first unread; jump scrolls and hides button.
  - Sending / failed: per-message `Sending…` and "Not sent" (Retry/Remove quiet actions).
  - Deleted: tombstone "This message was deleted." — elapsed slot preserved; no author actions; accessible name "Message deleted".
  - Offline: connection banner + disabled composer/helper.
  - Error history: inline `ErrorState` "We couldn't load messages." / **Try again**; composer remains visible (enabled if online; history error is independent).
  - Deleted while viewing: replaced in place; focus stays on list; live region announces "Message deleted."
- **Header extras:** member avatar-stack button (`aria-haspopup="dialog"`, accessible "View 4 members"), Search button (⌘K reserved; clicking may focus a quick-switch search only if implemented; otherwise keep visible affordance that opens search palette when shipped — no dead controls; document as future if unimplemented), community settings via community switcher for owner/admin. No member-list toggle for a permanent column (there is no permanent column). **Member dialog/popover:** grouped Owner/Admin/Member with presence labels; empty groups hidden; closes via X/Esc/outside click; focus returns to trigger.
- **No role-coloured usernames:** Owner/Admin/Member badges are neutral text pills with optional icon, not username colours.

### M3 — Voice room

- **Purpose:** show who is in a voice room and provide explicit join/switch/leave controls.
- **Modern Cordial voice stage:** connected/viewing room uses the roster-first 256 px sidebar (desktop) with header (8 px success dot + room name in `--type-title-md` + mono elapsed timer `00:14:32` tabular, or state text) and participant rows (40 px avatar with 2 px success speaking ring + 2 px offset when speaking; name `--type-title-md`; status `Speaking` / `Listening` / `Muted` in `--type-body-sm`; `Muted` adds MicOff icon + `--color-error` text; active speaker row `surface-high` radius 12 px). Quiet room controls at sidebar bottom (`surface-high` radius 12 px hairline; 36–44 px square ghost Mute/Unmute and Deafen/HeadphoneOff toggles with accessible names + tooltips; carmine `Leave` button). Main stage: not connected → room heading, explainer "Join to talk. Your microphone is only used while you're connected.", roster or empty state, primary **`Join {room}`** (e.g., `Join Lounge`; if connected elsewhere **Switch here** + caption); connecting/permission states with `Cancel`; connected → stage shows connected status (`Connected`, `You are muted` when muted), disconnection/leave actions; no floating media card, no `ON AIR` broadcast jargon, no five-tick measure motif. Android: top bar with success dot + room name + mono timer + compact carmine `Leave`; scrolling roster cards; bottom fixed round controls + carmine `End`/`Leave` pill; persistent 44–56 px mini-bar when browsing elsewhere opens expanded sheet/screen. Labels stay plain action labels: `Join {room}`/`Join`, `Leave`, `Mute`, `Deafen`, `Switch here`.
- **Key components:** voice room layout (roster sidebar + stage), `VoiceParticipantRow`, `VoiceControls`, `VoiceMiniBar`/sheet, `OnAirCard` in regular sidebar, pre-join explainer, primary CTA **Join {room}** / **Switch here**, `EmptyState`, `ErrorState`, `ConnectionBanner`.
- **States:**
  - Empty, not in room: no participants; `EmptyState` "No one's here yet" / "Join voice to start talking. Your microphone stays off until you join." / primary **Join {room}** (compact `Join Lounge`).
  - Occupied, not connected: participant rows for connected users; CTA **Join {room}** (or **Switch here** + caption when connected elsewhere).
  - Requesting permission / connecting / connected / denied / no mic / error / reconnecting: per F-07 table. Connected state shows status `Connected` and `You are muted` when applicable; main CTA replaced by status + **Leave** (and On Air card/mini-bar persists on other screens).
  - Participant row states: speaking (success 2 px ring + slow 2 s pulse while speaking + `Speaking`; static ring under reduced motion), listening (`Listening`), muted (MicOff + `Muted` error text), deafened (HeadphoneOff + label), `You` marker, connection issue ("Reconnecting" badge + text).
  - Long content: roster/stage scrolls within main area; mobile roster cards stack; participant count never overflows header; names truncate with full accessible labels.
  - Channel unavailable/deleted: `ErrorState` "This channel is no longer available." / **Back to channels**.

### M4 — Friends

- **Purpose:** find friends, manage requests and blocked users, and start 1:1 calls.
- **Modern Cordial layout:** single 256 px sidebar swaps to Friends filters: top community badge + name (back to workspace/switcher), vertical text filters **People** (count `4` mono right), **Online** (count `2`), **Requests** (carmine count pill e.g., `1`), **Blocked**; active row `surface-highest` + 6 px carmine dot + `--type-label` + `aria-current="page"`; bottom self row (avatar, username, mark/wordmark). Content header shows active filter title (`Online`) in `--type-title-lg` + count line (`2 friends available right now` in `--type-body-sm` muted), bottom hairline. Centered content `max-w-3xl` (768 px export / 896 px target allowed), 24 px padding:
  - **Add by username card:** `surface-low`, 12 px radius, hairline, padding 16–24 px; heading `Add by username` (`--type-title-md`), helper `Send a friend request using their Vimto handle.` (`--type-body-sm` muted); inline form with mono `@username` input (`surface-lowest`, 8 px radius, outline border, `aria-label="Friend username"`) + carmine primary **Add Friend** button (desktop; mobile compact visible `Add` with accessible name `Add Friend`).
  - **Friend rows:** flat hairline-divided list (`divide-y` outline-variant), each row flex space-between padding 12 px, hover `surface-low` radius 8 px; left: 36 px circular avatar with 10 px success presence dot + 2 px cutout ring, identity block = display name (`--type-title-md` neutral) + `@username` mono muted on one baseline, status line (`--type-body-sm` muted: `In lounge`, `Online`, `Offline · · Last seen …`, `In a call`); right: quiet text action buttons `Voice`, `Video`, `Remove` in `--type-label` `on-surface-variant` (hover `on-surface`; `Remove` hover `--color-error` with icon; opacity 80% → 100% hover desktop; always visible mobile shows `Voice`/`Video`; ≥44 px targets). No icon-only call pills, no role-coloured names, no cards per row.
- **Mobile:** top bar `Friends`; horizontal filter strip under top bar (`People / Online / Requests / Blocked`, active `--type-label` + 2 px carmine underline); Add-by-username card (16 px padding, compact `Add` button); flat divided rows with avatar + presence dot + name + mono handle and `Voice`/`Video` text actions; identity tap opens profile sheet.
- **Key components:** `FriendsFilterList` (sidebar desktop / underline strip mobile), `AddByUsernameCard`, `FriendRow`, `FriendRequestRow`, `BlockedRow`, `Avatar`, `PresenceIndicator`, profile dialog/sheet, `EmptyState`, `ErrorState`, `ConnectionBanner`.
- **States:**
  - Loading: skeleton list (5 rows: avatar circle + two text bars + action bars).
  - People/Online empty (no friends): "No friends yet" / "Add someone by their Vimto username to see when they're online and start a call." / **Add Friend**.
  - Online empty with friends: "No one's online right now" / "Your friends will appear here when they come online."
  - Requests empty: "No pending requests" / "Friend requests you send or receive will show up here." / **Add Friend**.
  - Blocked empty: "No blocked users" / "People you block will appear here. They can't send you friend requests or call you."
  - Add by username states: idle, sending (`Sending request…`), success panel "Request sent to @{username}." + **Done** (outgoing row appears under Requests with "Pending" pill + **Cancel request**), inline errors per F-06 (unknown user, self, already friends, already sent, blocked).
  - Requests: incoming row with avatar/name/`@username`/`Wants to be friends` + **Accept** (carmine primary) + **Decline** (secondary/ghost, not danger); busy spinners; accept/decline copy per F-06. Outgoing row with "Request sent" + Clock icon + **Cancel request**. Remove friend via "Remove" opens confirm per UX (`Remove friend?` / actions **Cancel** / **Remove**; copy consistent with F-06 block flow; on success toast `Removed @{username}.`).
  - Presence groups: optional quiet heading "Online" / "Offline — 1" in sentence case `--type-body-sm` (no all-caps tracked overline); each row still carries full presence label text.
  - Offline: cached read-only + banner; actions disabled with helper "You're offline. Reconnect to manage friends."
  - Error: "We couldn't load your friends." / **Try again**.
  - Long content: list scrolls; names truncate; presence label never truncates below full word where possible.

### M5 — User profile

- **Purpose:** show identity and relationship state; provide friend/call/block actions.
- **Presentation:** desktop centered dialog 420 px (`--layout-dialog-sm`, `surface-low`, 16 px radius, hairline, scrim no blur); Android full-screen pushed sheet or large bottom sheet (max 92%). Close via X/Back/Esc/scrim.
- **Content:** flat header (no banner gradients/colours), large circular `Avatar` (80 px, `surface-highest` monogram or image) with presence dot, display name in `--type-title-lg`, `@username` in `--type-mono` muted, role pills only if shown from a community member dialog (Owner/Admin, text + icon), bio (`--type-body`) if set, presence line ("Online", "Offline · Last seen {relative}" if available else "Offline", "In voice", "In a call"). No mutual friends count in v1.
- **Actions by relationship:**
  - Friend: carmine primary **Call**, secondary **Video call**, ghost/error-tonal **Block**, Close. No text-message action (direct messages not in v1).
  - Incoming request: **Accept** (carmine) / **Decline** (secondary).
  - Outgoing request: disabled **Request sent** + **Cancel request**.
  - Stranger: **Add Friend** (carmine) + **Block**.
  - Blocked: **Unblock** (+ helper "Unblocking doesn't restore your friendship.").
  - Self: **Edit profile** (opens Settings → Profile).
- **States:** loading skeleton; not-found/removed → `ErrorState` "This user couldn't be found." / **Close**; offline actions disabled; action loading/error inline.
- **Accessibility:** dialog labelled by display name; focus trapped; initial focus heading or first action; close returns focus to invoking element.

### M6 — Settings / You

- **Purpose:** manage own profile, account, and see future device/sound settings.
- **Presentation:** desktop dialog 720×560 px (`--layout-dialog-lg`, max 90vw/85vh, `surface-low`, 16 px radius, hairline) with left tab list (Profile, Account, Voice & video, Notifications & sounds) and Close; tabs are underline/text tabs (active carmine underline/indicator, no pill segments except optional status badges). Android **You** screen (from sidebar drawer/self row): profile summary block at top (Avatar, display name, `@username` mono, presence "Online") + scrollable sections or segmented sub-tabs for Profile / Account / Voice & video / Notifications & sounds; profile edit inline.
- **Profile section (reconciled with shipped Phase 1 compact editor):**
  - Avatar preview showing profile image when Avatar URL valid and loads, else generated initials monogram on `--color-surface-highest` with `--color-on-surface` (uniform theme colour; **no colour picker/swatches**); failed image falls back to monogram.
  - Editable: **Display name** (required 1–64; helper "The name shown in chats."; error "Display name must be 64 characters or fewer."), **Bio** (optional ≤280; helper "Optional. A short note about you."; placeholder "Tell people a little about yourself."; counter always visible `{n} / 280` in mono), **Avatar URL** (optional ≤512; full `http://`/`https://` URL; helper "Optional. A direct image link (http or https, up to 512 characters)."; placeholder `https://…`; error "Enter a full http:// or https:// image URL.").
  - Read-only: Username `@username` (mono; helper "Signed in as @{username}. Usernames can't be changed in this release.").
  - **Save changes** carmine primary, disabled until dirty+valid; loading "Saving changes…"; PATCH only changed fields, explicit `null` clears Bio/Avatar URL. **Discard changes** secondary/ghost (disabled when clean) restores server values and clears errors. Success inline `role="status"` alert "Profile updated." (persistent until next edit/discard; not toast); errors inline (offline: "You're offline. Reconnect to save your profile."; generic: "Couldn't save your profile. Try again."; 429: "Too many attempts. Try again in …").
  - Phase 1 ships the compact Profile card in the authenticated placeholder shell (no Settings tabs yet); future Settings dialog reuses same fields/behaviour.
- **Account section:**
  - Username `@username` (mono; helper "Usernames can't be changed in this release.").
  - **Sign out:** Phase 1 authenticated shell provides a direct **Sign out** button (LogOut icon, error-tonal/ghost treatment, no confirmation dialog) in the header/self menu. It clears local session/persisted refresh token, best-effort server revoke without blocking, returns to Sign In, shows inline info notice "Signed out." Future Settings → Account adds confirmation: "Sign out of Vimto?" / "You'll need to sign in again on this device." / **Cancel** / **Sign out**; future sign-out also leaves voice/calls.
  - Change password: placeholder in v1 — disabled row "Change password — Coming in a later update" (not an active form).
  - App name/version and footer server health line ("Server: checking…" / "Server: connected" + app/version / "Server: unreachable" + **Retry**) in Phase 1 shell footer; no external links required.
- **Voice & video section (placeholders, disabled with clear "Coming later" pills/badges):**
  - Microphone select (placeholder "System default microphone"), Speaker select ("System default speaker"), Camera select ("System default camera"), each disabled with lock/soon cue and helper "Device selection is coming in a later update. Vimto currently uses your system defaults."
  - "Test microphone" disabled placeholder; "Camera preview" disabled placeholder.
  - Informational active behaviour: "Microphone access is only requested when you join a voice channel or start or accept a call." plus current permission status if available ("Microphone: Allowed / Blocked / Not requested yet") with **Open settings** on Android where supported (one functional element if platform APIs allow; otherwise status text only).
- **Notifications & sounds section (placeholders, in-app only):**
  - Flat tonal notice band (surface-low, hairline, 8–12 px radius; not a card stack): "Vimto only notifies you while the app is open. Push notifications for closed-app messages and calls are planned for a later release."
  - Disabled toggles with "Coming later" badges: "Message sounds" (off), "Message notifications" (in-app, future), "Push notifications (mobile)" (future); non-interactive status row "Incoming call ringtone: On while Vimto is open" and note volume controlled by system/media volume.
- **States (future Settings dialog; Phase 1 profile states per §1.2):** loading own profile skeleton, load error "We couldn't load your settings." / **Try again**, validation, saving, saved inline status "Profile updated.", offline (Save disabled; read-only notice).

### M7 — Community settings

**Access:** community switcher/content header menu → **Community settings**. Visible to owner and admin; regular members do not see the entry. Defensive deep-link shows permission error "You don't have permission to manage this community." / **Back**.

**Presentation:** desktop Dialog 720 px (`--layout-dialog-lg`, max 92vw/88vh, `surface-low`, 16 px radius, hairline) with header (28 px community badge + name + Close IconButton), underline tabs **General**, **Invites**, **Members**, **Channels**, and content pane; mobile pushed full screen with Back + tab row/underline strip. Header shows community monogram/avatar + name.

**Tab: General**
- Read-only community summary: 28 px monogram badge + name, member count in mono, owner display name/`@username`; helper explaining community creation/renaming is out of v1 if no endpoint exists ("Community names are managed outside Vimto in this release."). No fake editable controls. (Export tab list includes General; prior docs started at Invites — General is a flat summary tab to match the export without inventing backend features.)

**Tab: Invites**
- Invite-code block "Community invite code": rounded 12 px `surface-lowest`/`surface-low` box, hairline/control border, padding 12–16 px; code in `--type-mono` grouped (e.g. `VIMT-7K2Q-9XPD`), **Copy** IconButton with label + live region "Invite code copied."; helper "Anyone with this code can join this community. Share it only with people you trust."
- **Rotate code** error-tonal/ghost button (RotateCw + label) opens confirmation dialog: title "Rotate invite code?", body "The current code will stop working immediately. People who already joined stay in the community.", buttons **Cancel** / **Rotate code** (danger). On success code updates, toast "Invite code rotated. The old code no longer works." Focus moves to new code with announcement.
- Copy success: icon changes to Check for 2 s, live region "Invite code copied."; failure toast "Couldn't copy. Select the code and copy it manually."
- Loading: code skeleton; error "We couldn't load the invite code." / **Try again**.

**Tab: Members**
- Search/filter field "Search members" (client-side filter); counts "Members — {n}" in mono.
- List grouped by role: Owner, Admins, Members (quiet sentence-case section labels). Row: `avatar + presence`, display name, `@username` mono, role pill (`Owner`/`Admin`/`Member`, neutral with icon where helpful), overflow Menu with allowed actions:
  - Owner viewing: for admins → "Move to member"; for members → "Make admin"; for non-self others → "Kick member". Owner row has no destructive actions. Owner cannot kick/demote self; transfer out of v1.
  - Admin viewing: "Kick member" for members only; no role changes; cannot kick admins or owner.
  - Kicking confirm: "Kick @{username}? They'll be removed from {community} and can only rejoin with a valid invite code." / **Cancel** / **Kick** (danger). On success member disappears live; toast "Kicked @{username}." Kicked user redirected to channel list/no-community state with notice "You were removed from {community}." if viewing.
  - Promotion immediate with toast "@{username} is now an admin."; demotion confirm "Remove admin role from @{username}?" / **Cancel** / **Remove admin**; toast "@{username} is now a member."
- **Danger zone** (owner only, bottom of Members tab): flat `surface-high` block with 1 px error/error-container outline, 12 px radius; heading "Delete community" in `--type-title-md`, copy; error-tonal/danger **Delete community** button opens confirmation: title "Delete {community}?", body "This permanently deletes all channels, messages, and memberships in this community. This can't be undone.", field label `Type "{community}" to confirm`, buttons **Cancel** / **Delete community** (danger, disabled until exact name typed). On success close settings, remove community from switcher, select fallback or No communities, toast "Deleted {community}." On failure keep dialog open with inline error "Couldn't delete the community. Try again."
- For admin (non-owner) danger zone absent. Owner row always has Owner pill with lock icon.

**Tab: Channels**
- Grouped lists Text and Voice channels (quiet sentence-case labels; no all-caps tracking). Row: type icon (Hash/Mic), name, type label, overflow Menu **Rename**, **Delete**, **Move up**, **Move down**. Owner/admin can use all.
- **Add channel** carmine primary opens dialog/sheet: type segmented/radio (**Text channel** / **Voice channel**), name field (helper "Lowercase letters, numbers, and hyphens; 1–32 characters."), buttons **Cancel** / **Create channel**. Errors: "A channel with that name already exists." / "Enter a channel name." / "Channel names can only use lowercase letters, numbers, and hyphens."
- **Rename channel** dialog prefilled with name; **Save**; duplicate/invalid errors inline.
- **Delete channel** confirm: "Delete #{name}? All messages in this channel will be permanently deleted. This can't be undone." / **Cancel** / **Delete channel** (danger). Voice variant: "Delete {name}? Anyone connected will be disconnected." On success viewers redirected with toast "This channel was deleted." Delete is permanent.
- Empty (no channels of type or none): "No channels yet" / "Create a text or voice channel so your community can start talking." / **Add channel**.
- Loading skeleton rows; error "We couldn't load channels." / **Try again**; offline controls disabled with helper "You're offline. Reconnect to manage channels."

**General states for M7:** permission denied (hidden entry; defensive view "You don't have permission to manage this community." / **Back**), community deleted while open (close settings, toast "This community no longer exists."), offline banner; all destructive dialogs trap focus, initial focus on Cancel, Escape cancels; use flat hairlines/pills (no stamps).

### O1 — Join community dialog

Covered in F-03. Desktop centered Dialog 420 px (`--layout-dialog-sm`, `surface-low`, 16 px radius, hairline, scrim no blur); Android bottom sheet or full-width dialog with keyboard-aware positioning. Title "Join a community"; field label "Invite code" with mono input, placeholder "e.g. VIMT-7K2Q-9XPD" (illustrative format), helper "Enter the invite code you were given.", inline error, actions **Cancel** (ghost/secondary) and **Join** (carmine primary; `Joining…`). Autofocus input on desktop; Android opens keyboard only if it does not obscure actions (focus input but keep dialog above keyboard).

### O2 — Call overlay

Covered in F-08/F-09. Full-viewport overlay above the shell (`--z-call`) on a fixed opaque dark stage `#111110` in both themes, with no shell interaction behind it. Incoming/outgoing use a centered column/card (`surface-low`/`--stage-card-bg` `#191918`, 16 px radius, hairline `--stage-card-border`, optional max 560 px; call controls use `surface-high` circle/pill tokens). Active video fills the overlay with controls overlaid using a neutral functional scrim (never colored/blurred gradients); active voice uses centered card/column. On Android fills screen including behind status/navigation bars, respecting safe-area insets for controls. Incoming call overlay has no close X — only **Decline** and **Accept**; outgoing has **Cancel**; active has **End Call** (compact mobile label `End` with accessible name `End Call`). No Drop/seal/meter motif.

**Voice-only active call:** remote avatar (112 px) with speaking ring + name + `Connected · 02:14` mono; controls Mute + carmine **End Call**. **Video active call:** full-bleed remote video stage, PiP self-view (`aria-hidden`), header name + `1:1 Call · 04:18` mono + `HD Video` pill, controls Mute, Camera, carmine **End Call**.

---

## 6. Microcopy guidelines

### 6.1 Voice and tone

- **Calm, direct, human.** Short sentences. No hype, no exclamation marks. No jargon ("WebSocket", "ICE", "SFU", "presence" as UI copy) in user-facing text. No decorative numbering, lore or ledger metaphor.
- **Second person, active voice.** "Join Lounge" not "Voice channel joining"; "You're offline" not "Connection error 0". Action labels are specific and verb-first.
- **Action labels match the export's Title Case** for the short primary verbs: `Sign In`, `Create Account`, `Sign Out`, `Send`, `Add Friend`, `Join`, `Join Lounge`, `Leave`, `End Call`, `Voice`, `Video`, `Remove`. Compact mobile labels allowed: `Add` (accessible name "Add Friend"), `End` (accessible name "End Call"). Prose, headings, helpers and body copy use sentence case ("Welcome back", "Sign in to your communities and friends", "No one's here yet").
- **Say what happened and what to do next.** Errors include a cause where known and one clear next step.
- **Don't blame the user.** Prefer "That invite code is invalid or has expired." over "You entered the wrong code."
- **Don't over-explain security internals.** State the rule simply ("Vimto is invite-only.").
- **Ellipsis:** use the single character `…` in progress labels and placeholders ("Joining…", "Write a message…").
- **Punctuation:** complete sentences in helper/error copy end with a period; button labels, tabs, pills and short badges have no period.
- **No dark patterns:** destructive confirmations name the exact object and consequence; cancel is always available and initially focused; no countdown pressure except the actual 30-second call ring, described by overlay copy (`Calling…`/`Ringing…` and timeout state).
- **No decorative metadata:** channels are `general`, `match-clips`, `patch-notes`, `lounge` — never `01 # general`. Timestamps are `18:04`; handles are `@username`; counts are plain numbers (`2 in room`, `4`, `1`).

### 6.2 Terminology

| Concept | Use this | Not this | Notes |
|---|---|---|---|
| Private server | **Community** | Server, guild, group | "Server" may appear only in technical docs or `Server:` health copy. |
| Voice room action | **Join {room}** / **Leave** | Connect, Disconnect, Hang up | Visible `Join` / `Join Lounge` in On Air card and room CTA; `Leave` ends voice-room audio; accessible name "Leave {room}". |
| 1:1 call actions | **Call**, **Video call**, **Voice**, **Video**, **Accept**, **Decline**, **Cancel** (outgoing), **End Call** | Leave, Hang up, Join | `End Call` only for active/connecting calls; compact mobile `End` with accessible name "End Call". |
| Community membership | **Leave community** | Leave, Quit | Distinct from leaving a voice room; only inside community switcher/settings with confirmation where destructive. |
| Invite codes | **Registration code** (account creation) vs **Community invite code** / **Invite code** (joining a community) | Generic "invite" without qualifier | Never label both simply "invite code". Export mock labels the auth field `Invite Code (new accounts)`; product copy keeps "Registration code" on the Create Account tab. |
| Message removal | **Deleted message** / tombstone text "This message was deleted." | Unsend, recall | Deletion is permanent. |
| Own presence | **Online**, **Offline**, **In voice**, **In a call**, **In lounge** (context detail) | Away, DND, Busy | Mute/deafen are not presence. |
| Handle | **@{username}** in JetBrains Mono | @handle, tag, numbered member | Display name is shown alongside in Instrument Sans. |
| Community filter | **People**, **Online**, **Requests**, **Blocked** | All, Pending, Friends list tabs with counts as decorative | Requests count is an actionable carmine pill; no role-coloured usernames. |

### 6.3 Empty states (normative strings)

| Context | Title | Body | Action(s) |
|---|---|---|---|
| No communities | "No communities yet" | "Have an invite code? Join a private community to start chatting." | **Join with code** |
| Community switcher, no more communities | "Just the one community" | "Ask a friend for an invite code when you're ready to join another." | **Join with code** |
| No channels in community | "No channels yet" | "An owner or admin hasn't created channels yet. Check back soon." | — |
| Empty text channel | "This is the start of #{name}." | "Say hello — your first message will appear here." | — (composer active) |
| Empty voice room | "No one's here yet" | "Join voice to start talking. Your microphone stays off until you join." | **Join {room}** (e.g. **Join Lounge**) |
| No channel selected (desktop) | "Pick a channel" | "Choose a text or voice channel from the sidebar, or open Friends to see who's around." | — |
| No friends | "No friends yet" | "Add someone by their Vimto username to see when they're online and start a call." | **Add Friend** |
| Friends exist, none online | "No one's online right now" | "Your friends will appear here when they come online." | — |
| No pending requests | "No pending requests" | "Friend requests you send or receive will show up here." | **Add Friend** |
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
| Session expired | Title "Your session has expired."; body "Sign in again to continue."; action **Sign In** |
| Invalid registration code | "That registration code isn't valid or has already been used." |
| Username taken | "That username is already taken. Try another." Follow-up link: "Already yours? Log in instead" (switches to Sign In with the username prefilled). |
| Invalid username | "Enter a username." / "Username must be 3–32 characters." / "Use only letters, numbers, periods, and underscores." |
| Invalid display name / password | "Enter a display name." / "Display name must be 64 characters or fewer." / "Enter a password." / "Password must be at least 8 characters." / "Password must be 128 characters or fewer." |
| Registration code field | Label "Registration code"; helper "Ask the person who invited you for a code."; empty error "Enter your registration code."; case-insensitive (server-trimmed); uppercase display is convenience only. |
| Username helper | "3–32 characters. Lowercase letters, numbers, periods, and underscores. This is how friends find you." (input lowercased; allowed `[a-z0-9_.]`). |
| Account created, auto sign-in succeeds | Enters the app directly; no notice. |
| Account created, auto sign-in fails | Sign In inline success notice "Account created. Sign in to continue." with username prefilled. |
| Signed out | Sign In inline info notice "Signed out." |
| Wrong credentials | "Incorrect username or password." |
| Sign In rate limited | "Too many attempts. Try again in {seconds} seconds." |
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
| Voice left | Toast "Left {channel}." |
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
| Message send failed | Toast "Message wasn't sent. Try again."; row "Not sent" |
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

- Buttons are verb-first and specific, using the exported Title Case action labels: **Sign In**, **Create Account**, **Sign Out**, **Send**, **Add Friend** (compact mobile **Add**), **Join**, **Join Lounge**, **Leave**, **End Call** (compact mobile **End**), **Save changes**, **Discard changes**, **Delete message**, **Rotate code**, **Kick**, **Delete community**, **Accept**, **Decline**, **Cancel**, **Call**, **Video call**. Avoid generic "OK" and "Submit". Secondary actions on rows may be quiet text buttons (**Voice**, **Video**, **Remove**).
- Secondary/cancel wording is consistent: **Cancel**, **Close**, **Back**, **Dismiss**, **Try again**, **Retry**. Use **Try again** for user-initiated retry buttons; **Retry** is reserved for per-message resend and offline banner actions, matching this doc.
- Loading labels keep the verb and append an ellipsis: "Create Account" → "Creating account…"; "Sign In" → "Signing in…"; "Save changes" → "Saving changes…"; "Join" → "Joining…"; "Add Friend" → "Sending request…" where the action is a request.
- Icon-only buttons always have an accessible name matching the visible tooltip/label ("Mute", "Unmute", "Deafen", "Undeafen", "Leave lounge", "End Call", "More actions", "Copy invite code", "Open channels"). Where space allows on primary mobile controls, show text.
- No label uses decorative numbering, ledger/issue numbering, stamp/seal metaphor or droplet/drink language.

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
2. Single sidebar: CommunitySwitcher (switch community, Join with code, Friends, Profile/Settings, Sign out in its menu) → channel rows or Friends text filters (roving tabindex; Up/Down moves, Enter/Space activates, Home/End jump) → On Air card controls (when visible) → self row / wordmark link.
3. Content header: member avatar-stack popover/dialog trigger → Search (when shipped) / header menu.
4. Content body: message list (Tab enters at the most recent focusable message action or first interactive element; PageUp/PageDown/Home/End scroll the message list when it has focus) → composer → Send. Friends: Add-by-username form → friend rows (identity → Voice → Video → Remove) ; Voice: roster/controls.
5. Member dialog/popover (when open): member rows/actions.
6. Voice mini-bar (mobile, when visible) → connection banner only if it contains a focusable Retry (banner appears at top of content in DOM order; focus does not move automatically when it appears).

**Rules**
- **Focus visible always:** a 2 px high-contrast focus ring with a 2 px offset (tokens in `DESIGN_TOKENS.md`). Never use `outline: none` without an equivalent visible focus indicator.
- **DOM order matches visual order.** Do not use positive `tabindex`. Sidebar channel/Friends lists use a single tab stop plus arrow-key navigation; drawer/menus trap focus while open.
- **Overlays trap focus.** Modal, bottom sheet, settings dialog, community settings, join dialog, profile, and call overlays trap Tab/Shift+Tab, set initial focus to the first meaningful element or dialog heading, and restore focus to the invoking control on close (unless the invoking control no longer exists, in which case focus moves to the content heading or next logical container).
- **Esc** closes the topmost overlay/menu/sheet/tooltip, equivalent to Cancel. Esc does **not** dismiss an incoming or active call (explicit Decline/Accept/End Call only); Esc/Back cancels outgoing ringing.
- **Message actions:** hovering a message reveals quiet Copy/More actions and a visible **More actions** button; keyboard focus within the message (`focus-within`) reveals the same actions. The "More actions" button is always reachable by Tab. `Shift+F10` or the Context Menu key opens the same menu; arrow keys navigate menu items, Home/End jump, Esc closes and returns focus to the message's More actions button.
- **Menus/popovers:** trigger has `aria-haspopup="menu"` and `aria-expanded`; menu items use `role="menuitem"`; arrow keys/Home/End move; typing does not need typeahead in v1; Esc closes and returns focus to trigger.
- **Composer:** Enter sends, Shift+Enter newline on desktop. If IME composition is active (e.g., Japanese/Chinese/Korean input), Enter confirms composition and does not send. Screen-reader users can disable Enter-to-send? Not required in v1; Shift+Enter and Enter behave as native textarea semantics except send; describe the send shortcut in the composer's accessible help text ("Press Enter to send, Shift+Enter for a new line").
- **Drag-and-drop is never required.** Channel reordering uses menu alternatives (Move up/Move down).

### 7.3 Keyboard shortcuts (desktop; reserved on Android hardware keyboards)

| Shortcut | Action | Scope / rules |
|---|---|---|
| `Esc` | Close topmost overlay/menu/sheet/tooltip; equivalent to Cancel/Decline for outgoing call ringing. | Never ends an active call or declines an incoming call. Does not leave voice. |
| `Ctrl+Shift+M` (Windows) / `Cmd+Shift+M` (macOS if ever supported) | Toggle mute while connected to a voice channel or active 1:1 call. | Only active when in voice/call. Does not trigger mic permission. If deafened, shows toast/tooltip "Undeafen to change your microphone." and does not unmute. Never fires while focus is in a text field unless the shortcut includes Ctrl/Cmd (it does). |
| `Ctrl+K` / `Cmd+K` | **Search / quick switcher — reserved.** | Reserved for workspace search; the export header shows a `Search ⌘K` trigger. Bind only when search ships; do not ship a dead button in v1. |
| `Enter` / `Shift+Enter` | Send / newline in the composer. | Not active in other inputs. |
| `Tab` / `Shift+Tab` | Move focus. | Standard. |
| `Space` / `Enter` | Activate buttons, links, sidebar/channel/friend items. | Buttons activate on Space/Enter; links on Enter. |
| `PageUp` / `PageDown` / `Home` / `End` | Scroll focused message list. | Only when message list or a message is focused. |
| `↑` / `↓` / `Home` / `End` | Navigate menus, tabs, sidebar channel/friend lists, member lists. | Roving tabindex pattern. |

No single-key shortcuts (e.g., plain `M`) are enabled in v1, avoiding conflicts with typing and screen-reader quick navigation. Shortcuts are not customizable in v1.

### 7.4 Screen reader and semantics

- **Landmarks (desktop shell):** `<aside aria-label="Workspace navigation">` for the single sidebar, `<nav aria-label="Channels in {community}">` or `<nav aria-label="People filters">` inside it, `<header>` for content header, `<main>` for content, `<aside aria-label="Members">` only when the member dialog/popover is open, `<section aria-label="Participants">` for voice roster, banner as `role="status"` (offline/reconnecting) or containing an alert only when immediate action is required.
- **Headings:** one `h1` per screen/view (channel name `general`, "Friends", "Settings", "Community settings"). Section headings (voice roster groups, "Online"/"Offline", dialog sections) are `h2`/`h3` with accessible names.
- **Dialogs:** `role="dialog" aria-modal="true"` with `aria-labelledby` pointing to the title and `aria-describedby` for explanatory body when present. Bottom sheets use the same dialog semantics.
- **Messages:** rendered as a list (`role="list"` with `role="listitem"`), each message group/article labelled by author and time. Author name, timestamp (with full date/time in accessible label), "edited" marker, and tombstone text are all in the accessibility tree. Pending state has accessible text "Sending" / "Not sent".
- **Live regions:**
  - Polite: new message in the open channel when the user is not actively typing? To avoid interrupting typing, announce only when the message list is focused or via a single concise live-region message "New message from {author} in #{channel}" while the user is in the composer; do not read full message bodies while typing. Typing indicators are not announced. Back-online toast, calls state changes ("Calling {name}", "Ringing", "{Name} accepted the call", "Call ended"), voice state changes ("Connected to {channel}", "You are muted", "Microphone access is blocked"). Toast messages use a polite status region except errors that need immediate attention, which use `role="alert"` sparingly.
  - Unread count changes are reflected in accessible names and not announced on every event.
- **Icons:** decorative icons have `aria-hidden="true"`; icon-only controls require an accessible name via `aria-label` or visually hidden text. Status icons that convey information (presence, mute, role lock) include accessible text or are paired with visible text.
- **Toggles:** mic, camera, and deafen use `aria-pressed` (toggle button pattern) with a stable accessible name and separate visible status text. Mute: accessible name "Mute microphone", `aria-pressed="true"` when muted, with visible status "You are muted". Camera: accessible name "Camera", `aria-pressed="true"` when the camera is on, with visible status "Camera off" when off; the desktop tooltip names the next action ("Turn camera off" / "Turn camera on") without changing the accessible name. Toggle icons swap (Mic/MicOff, Video/VideoOff) and use neutral pressed surfaces, never carmine/error, so "off" does not read as an error. For buttons that change both label and action (e.g., "Copy" → "Copied"), announce via live region.
- **Forms:** visible labels are always present (no placeholder-only fields). Helpers/errors use `aria-describedby`; invalid fields use `aria-invalid="true"`. Required fields are indicated with visible "(required)" or helper text and `aria-required="true"` rather than an unexplained asterisk.
- **Timers:** call duration is not an ARIA live region (do not announce every second). The 30-second ringing timeout is announced through state changes ("No answer"). Toasts auto-dismiss after a duration but are not the sole carrier of essential information (errors also persist inline or in the relevant surface).

### 7.5 Presence and status: never color alone

Every presence display combines **color + icon/shape + text**:

| Presence | Icon/shape | Text label | Color token (dark/light) |
|---|---|---|---|
| Online | Filled success circle (10 px on avatars, 8 px solo) with a 2 px cutout ring matching the row surface | "Online" | `--color-presence-online` |
| Offline | Hollow ring (or filled circle with slash in list views) | "Offline" (plus "· Last seen 2h ago" if available) | `--color-presence-offline` |
| In voice | Amber Mic/Volume2 glyph (+ optional 8 px dot in compact lists) | "In voice" (participant row in a voice room may add "In lounge"; the presence indicator says "In voice") | `--color-presence-voice` |
| In a call | Teal Phone glyph (+ optional dot in compact lists) | "In a call" | `--color-presence-call` |

- Presence dots on avatars are compact; their accessible name always includes the text label (e.g., `Avatar for Sam, Online`). Tooltips/long-press reveal the text label for help.
- Muted/deafened in voice uses mic-off/headphone-off icons + accessible label, plus "You are muted" for self. It never changes the presence label.
- Role badges use text ("Owner", "Admin") plus optional lock/shield icon; color is supplementary.
- Unread state uses a count/dot plus accessible "unread" text; active/selected navigation uses indicator shape + weight + `aria-current`.
- Error fields use error text/icon + message text + `aria-invalid` + error border; never a border colour alone.

### 7.6 Motion and reduced motion

- Honor `prefers-reduced-motion: reduce` at the OS/browser level on both Windows and Android.
- Reduced motion removes: sheet/dialog/drawer slide and scale transforms, speaking-ring pulse, typing-dot stagger (static 45% opacity), message enter animation, and skeleton shimmer (skeletons are already static). Replace with instant state changes or a short ≤100 ms opacity change. Progress spinners become static progress glyphs; never a pulsing ring.
- No parallax, autoplaying decorative animation, or confetti. Toasts appear/disappear without sliding under reduced motion.
- Voice speaking indication under reduced motion uses a static 2 px success ring/outline (not a pulsing ring); still paired with the visible/accessible "Speaking" label.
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
| New message in another channel | Unread dot/count on the channel row + aggregate dot on the community switcher/badge; no badge for own messages. | Off by default (no message chime in v1). | Per-server/channel notification settings, message sounds later. |
| New friend request | Requests count pill on the Friends filter + list row on arrival. | Silent. | Push later. |
| Friend request accepted | Friends list updates live; toast "You and @{username} are now friends." for the accepter; the requester sees the friend appear live (and a toast "@{username} accepted your friend request." if online). | Silent. | — |
| Kicked / community deleted / role changed | Toast + navigation change if viewing; live refresh of lists. | Silent. | — |
| Offline / reconnecting / back online | `ConnectionBanner` + "Back online." toast. | Silent. | — |

**Rules**
- Sound is supplementary: every sound event has a visible in-app signal. Never rely on audio alone. Android may use in-app vibration for incoming calls only if the platform supports it without extra permissions; otherwise omit.
- Because calls and messages only arrive while the app is open, Settings → Notifications & sounds explicitly states: "Vimto only notifies you while the app is open. Push notifications for closed-app messages and calls are planned for a later release."
- Shell health status ("Server: connected/unreachable") in the Phase 1 footer/colophon is informational and does not trigger sound or toast.
- Respect system "Do Not Disturb"/mute for audio output; no in-app override. No in-app "Do Not Disturb" presence state in v1.

---

## 9. Phase 2 placeholders and explicit non-goals for v1

These are represented only as clearly disabled placeholders or documentation notes; no dead interactive controls are shipped.

| Item | Phase 0/v1 treatment |
|---|---|
| Screen sharing | Not shown in v1 call controls. Reserved future control slot in the call overlay control cluster; do not render a disabled button during calls (keeps controls clean). |
| File sharing | No attachment button in the composer; no drag-and-drop upload affordance. Empty text channel copy does not mention files. |
| Group video calls | No "add caller" or group call UI. Voice channels support multiple participants for audio only in v1; video is 1:1. |
| Push notifications | Settings row marked "Coming later"; in-app-only notice band (§8). |
| Direct messages (text) | Not in v1; no "Message" action on friends/profiles. |
| Community creation UI | Not in v1. Communities are created/seeded out of band; the community switcher CTA is **Join with code** only. |
| Changing username / password / email | Username immutable in v1; password change and email are placeholders or absent. |
| Avatar image upload | No file upload in v1. Profile edit accepts an optional direct image URL (`http`/`https`, ≤512 characters); otherwise the avatar is a generated initials monogram on `--color-surface-highest` (uniform theme foreground). There is no avatar colour picker. |
| Custom status, DND/away, read receipts, reactions, threads, search | Not in v1; no placeholders in the main UI. |
| Shortcuts customization, quick switcher/search | Reserved; Ctrl/Cmd+K documented only; hide the Search trigger in v1 if not wired. |

---

## 10. Contract assumptions for the lead (to align with backend/architecture)

These are UX-level assumptions embedded in the copy and flows. If the backend contract differs, update the affected labels/states in this document rather than silently diverging in the UI.

1. **Credentials:** username + password sign-in. Usernames are normalized lowercase and must be 3–32 characters from `[a-z0-9_.]`; registration accepts a single-use, trimmed, **case-insensitive** registration code plus username, display name (1–64 characters), and password (8–128 characters). No email is collected. Profile updates accept display name (1–64), optional bio (≤280), and optional `avatar_url` (≤512, full `http`/`https` URL).
2. **Register then login:** `POST /v1/auth/register` creates the account only (201 `{ user }`) and does not issue a session. On 201 the client immediately calls login with the same username and password and enters the app on success. Only if that automatic login fails does it land on Sign In with the username prefilled and the notice "Account created. Sign in to continue." Sign In remains available for all subsequent sign-ins.
3. **Session storage:** in Tauri, the refresh token is persisted through the Rust `secure_store` commands in OS credential storage (Windows Credential Manager; platform keychain/secure store where available) so the app can restore a session on launch (F-02). In the non-Tauri browser dev preview, the refresh token is kept in module memory only, ends on page reload, and is never written to web storage; the UI notes this on both auth and authenticated screens. Later phases restore the last community after the bootstrap fetch.
4. **Bootstrap payload:** own profile, communities, channels per community, unread counts, friends summary, incoming pending-request count, and presence can be fetched in one or few calls so the shell can restore without waterfalls.
5. **Realtime events needed:** message created/deleted, typing (optional), presence updates (online/offline/in-voice/in-call, optional last seen), voice channel participant updates and speaking state, friend request lifecycle, member/role/channel changes, call signaling (ring/accept/decline/cancel/timeout/end). Message send acknowledgements carry an idempotency key/client nonce so pending rows reconcile and retry never duplicates.
6. **Caching for offline reading:** offline banner copy promises "messages will be available when you reconnect." For read-only offline browsing to work, the client needs a local cache (at minimum the last opened community/channel and recent messages). If Phase 0 cannot ship a cache, show the offline banner plus an `ErrorState` ("Messages will be available when you reconnect.") inside content rather than blank space; do not change the promise of the banner.
7. **Voice/call transport:** the UI needs connection-state events (requesting permission, connecting, connected, reconnecting, disconnected, failed) and remote media/mute state; speaking detection; a 30-second server-supported ring timeout with explicit timeout/cancel/decline events.
8. **Last seen:** optional. When the backend does not provide it, render only "Offline" and never invent timestamps.
9. **Community/channel permissions:** UI hides or disables actions based on the viewer's role and server-returned capabilities; the server remains authoritative. Role names come from the server but map to Owner/Admin/Member badges.
10. **Deletion semantics:** message deletion replaces content in place (tombstone) and is pushed to all clients in real time; community/channel deletion is permanent and redirects viewers.
