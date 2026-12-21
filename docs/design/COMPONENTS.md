# Vimto Component Specification — Modern Cordial

**Status:** Phase 0/1 component contract, restyled to the owner-approved **Vimto — Modern Cordial** visual system and the **Concept A “Meet” V** logo. Phases and behavior follow `UX_SPEC.md`; tokens are defined in `DESIGN_TOKENS.md`; brand rules in `BRAND.md`; ASCII frames in `WIREFRAMES.md`.

This file specifies anatomy, states, keyboard/ARIA behavior and Android adaptations. All CSS custom properties named here exist in `DESIGN_TOKENS.md`. Every component is theme-agnostic through semantic tokens (dark default, `[data-theme="light"]` override).

---

## 1. Conventions

- **Surfaces & depth:** flat tonal stepping (`--color-surface-lowest/low/default/high/highest`) + 1 px hairlines (`--border-hairline`). No elevation shadows, no blur/glass, no gradients, no print shadows. Cards are `surface-low` (or `surface-high` for On Air) at 12 px radius; auth/dialog containers are 16 px.
- **Type:** Instrument Sans (`--font-ui`) for every role except metadata; JetBrains Mono (`--font-mono`) for timestamps, handles, counts, codes and shortcuts. No serif. Use the semantic type tokens only (`--type-display`, `--type-display-sm`, `--type-headline`, `--type-title-lg`, `--type-title-md`, `--type-body`, `--type-body-sm`, `--type-label`, `--type-label-sm`, `--type-mono`, `--type-wordmark`).
- **Icons:** Lucide inline SVG, `--icon-stroke` 1.75, round caps/joins, `currentColor`; sizes 16/20/24. Decorative icons `aria-hidden="true" focusable="false"`. No icon fonts, Material Symbols or emoji.
- **Focus:** `:focus-visible` gets `outline: var(--focus-ring)` with `outline-offset: var(--focus-ring-offset)`; never remove focus styling without an equivalent. Focus rings are drawn outside hairline borders and must not be clipped by overflow containers.
- **Interactive states:** default → hover (colour/surface change, 120 ms `--duration-state`) → active (pressed surface) → focus-visible → disabled (muted `--color-text-disabled`, non-interactive) → loading (inline spinner + verb+`…` label, width stable). No transform/bounce.
- **Hit targets:** ≥44×44 px on Android and touch; desktop pointer targets ≥32×32 px with 8 px spacing. Every icon-only control has an accessible name; desktop shows a tooltip where space allows.
- **State never colour alone:** presence, speaking, muted, unread, error and destructive actions pair icon/shape + visible text (or accessible label) + colour.
- **Reduced motion:** under `prefers-reduced-motion: reduce`, remove slides/scales/pulses/shimmer; durations collapse to `--motion-reduce-duration`; spinners become static progress glyphs; speaking rings become static 2 px rings.
- **Copy:** labels use the exported action titles (`Sign In`, `Create Account`, `Send`, `Add Friend`, `Join Lounge`, `Join`, `Leave`, `End Call`) unless a compact platform label is noted (`Add`, `End` with full accessible name). Descriptive copy follows `UX_SPEC.md` §6.

---

## 2. Component inventory

### 2.1 Button

**Purpose:** primary, secondary, ghost and destructive actions.

| Variant | Rest | Hover | Active | Use |
|---|---|---|---|---|
| `primary` (carmine filled) | `--button-primary-bg` (`#C82838` dark / `#A50423` light), `--button-primary-fg` white | `--button-primary-bg-hover` | `--button-primary-bg-active` | `Sign In`, `Create Account`, `Send`, `Add Friend`, `Join`, `Join Lounge`, `Leave`, `End Call`, primary empty-state CTA |
| `secondary` (container-high) | `--button-secondary-bg` (`surface-high`), `--button-secondary-fg`, `--button-secondary-border` hairline | `surface-highest` | `surface-variant` | Secondary dialog actions, `Continue voice only`, `Retry` in panels |
| `ghost` | transparent, `--button-ghost-fg` (`on-surface-variant`) | `--button-ghost-bg-hover` (`surface-high`), `on-surface` | `surface-variant` | Quiet row actions, `Cancel`, `Close`, `Dismiss`, `Discard changes` |
| `danger` | `--button-danger-bg` (`#93000A` dark / `#BA1A1A` light), `--button-danger-fg` (`#FFDAD6` dark / white light) | `--button-danger-bg-hover` | darker press step | Final destructive confirmation only (`Delete community`, `Kick`, `Delete message`) with icon + explicit verb |
| `error-tonal` | `--button-error-tonal-bg` (`--color-error-container`), `--button-error-tonal-fg` (`--color-on-error-container`), 1 px error outline | slightly darker/brighter container | press | Destructive entry points inside dialogs/lists (e.g., `Delete community` entry, `Rotate code`) with Trash2/RotateCw + verb |

**Anatomy:** inline-flex, centred, gap `--button-icon-gap` (8 px); radius `--button-radius` (8 px, pill never for standard buttons); heights `--button-height-sm/md/lg` (32/40/44 desktop; 48 touch); padding `--button-pad-x`; font `--button-font` (`--type-label`, 14/20 600) or `--button-font-sm` for compact `Send`/small card actions. Optional leading Lucide 16–20 px icon; optional trailing icon. **Call `End Call` / voice `Leave` are carmine `primary` buttons per export**, with `PhoneOff` icon on desktop call bar. Destructive confirmations use `danger` with Trash2/UserMinus/RotateCw + explicit verb and name the object.

**States:** loading replaces the label with `Loading label…` (e.g., `Signing in…`, `Creating account…`, `Saving changes…`, `Joining…`), shows a 16 px spinner, disables repeats, preserves width/focus. Disabled uses `--button-disabled-bg`/`--button-disabled-fg`, flat, not focusable unless `aria-disabled` reason pattern is used for unavailable call/friend actions (kept focusable with reason appended to accessible name, tooltip, and state announced on activation).

**Accessibility:** real `<button type="button|submit">`; icon-only uses IconButton; labels match accessible names; 44 px minimum on Android.

### 2.2 IconButton

**Purpose:** compact icon-only actions (menu, search, close, mic, camera, composer tools, dialog close, copy, overflow).

- Square `--icon-button-size-sm` 32 px desktop / 44 px touch (`--icon-button-size-md` 36 px for toolbar/headers; call controls 44 px). Radius `--radius-md` (8 px) in product UI; `--radius-full` only on the call overlay controls (`Mute`, `Camera`). Transparent or `surface-high`, hover `surface-high`/`surface-highest`, 120 ms.
- Required accessible name via `aria-label` or visually hidden text. Toggles use `aria-pressed` and stable name (see 2.24). Disabled reduced to `--color-text-disabled` + tooltip reason.
- Do not use IconButton for primary text actions like `Sign In`, `Send` or `Add Friend`.

### 2.3 TextField

**Purpose:** single-line inputs across auth, profile, search and invite codes.

**Anatomy:** visible label above in `--type-label` (14/20 600) `--color-on-surface`; optional helper below in `--input-helper` (`--type-body-sm`, `on-surface-variant`); control `--input-bg` (`surface-lowest`), `--input-border` (`--border-control` — 1 px `--color-outline`, ≥3:1), `--input-radius` 8 px, `--input-pad-x/pad-y`, `--input-font` (`--type-body` 15/22; 16 px on Android via `--input-font-mobile`). Placeholder `--input-placeholder` (`on-surface-variant`) is illustrative only; labels never rely on placeholders.

**Variants:** standard text/password/URL; **mono** (`--input-mono` `--type-mono`) for `@username` and **Invite Code** inputs (`VMT-XXXX-XXXX`, `autoComplete="off"`, `autoCapitalize="characters"`, `autoCorrect="off"`, `spellCheck={false}`, uppercase display for convenience). Password keeps the show/hide IconButton inside the field (aria-label `Show password`/`Hide password`, `aria-pressed`). Search trigger is a button styled as a rounded 8 px `surface-low` field with `Search` icon, `Search` label, and right-aligned `⌘K` mono hint.

**States:** hover border `--color-outline`/strong; focus `border-color: var(--color-accent)` + 2 px `--focus-ring` with offset; error 1 px `--color-error` border + error icon + message text (`--type-body-sm`, `--color-error`) + `aria-invalid="true"` + `aria-describedby`; disabled `surface-variant` background, muted text, not focusable; read-only retains value, no edit. Errors never conveyed by border colour alone.

**Accessibility:** native `<input>` with visible label (`<label for>` or wrapping `<label>`), `autocomplete` values per UX_SPEC (username, current-password, new-password, nickname, url; off for invite/registration codes), `inputMode="url"` for Avatar URL, `aria-required` where required. Android input font ≥16 px to avoid zoom.

### 2.4 Textarea and MessageComposer

**Anatomy (composer):** rounded 12 px card (`--composer-radius` `--radius-lg`), `--composer-bg` `surface-low`, 1 px `--composer-border` hairline, padding 12 px; auto-growing textarea 2–6 lines desktop / 2–4 Android, placeholder `Write a message…`, `aria-label="Write a message"`; bottom tool row separated by 1 px `--composer-toolbar-border` containing quiet IconButtons (only controls that actually work — per UX §9 file upload/emoji pickers are not shipped in v1; do not render dead attach/emoji buttons) and right-aligned carmine `Send` button (`--send-bg`, `--send-fg`, 8 px radius, `--button-font-sm`, `Send`; compact mobile height 32–36, touch 44). No floating pill input.

**Behavior:** Enter sends / Shift+Enter newline on desktop; IME composition Enter confirms composition, never sends. Android Enter inserts newline; visible `Send` sends. Send disabled when trimmed value empty, offline or read-only; enabled styling otherwise. Counter appears at ≥1,800 chars (`1,800 / 2,000` in `--type-mono`), limit blocks input, pasted overflow trimmed with helper `Messages can be up to 2,000 characters.` Drafts persist per channel in memory only. Offline disables textarea and shows helper above composer `You're offline. Reconnect to send messages.`; read-only replaces composer with `You don't have permission to send messages in this channel.` Rate-limit shows an inline alert while keeping the draft editable. Pending/failed messages handled by MessageRow.

**TextareaField (Profile Bio):** label + always-visible counter `{n} / 280` in `--type-mono` aligned top-right of the label row; boxed textarea min 3 rows, `--input-bg`/`--input-border`/8 px radius, helper `Optional. A short note about you.`, placeholder `Tell people a little about yourself.`

### 2.5 Avatar

**Purpose:** user initials or profile image.

- Circle (`--avatar-radius: var(--radius-full)`), monogram initials in Instrument Sans `--type-label-sm` 600 on `--color-surface-highest` with `--color-on-surface` text (dark `#EEEEEC` on `#31312E`, light `#21201C` on `#E2E1DE`); profile image `<img>` with `object-fit: cover` fills the circle when `avatar_url` loads; failure silently falls back to monogram. No avatar colour picker/swatches — colour is uniform per theme.
- Sizes: `--avatar-size-xs` 20 px (mobile stack), `sm` 24 px (overlapping stacks/On Air), `md` 28 px (sidebar footer/community badge context), `base` 32 px (messages), `lg` 36 px (friends), `xl` 40 px (voice roster desktop/mobile), `call` 112 px (`--call-avatar-lg`; Instrument Sans 700 32 px initials for the call stage).
- Presence dot sits bottom-right: 10 px (`--presence-dot-size`) success `--color-presence-online` with 2 px cutout ring matching the row surface (`--color-presence-cutout`/context). Only present on presence-bearing surfaces (friends, roster); give the combined avatar+dot an accessible name including the presence label.

### 2.6 PresenceIndicator

- Compact forms: avatar dot + visible text label (`Online`, `Offline`, `In voice`, `In a call`, `In lounge`). Standalone inline variant: 8 px dot (`success`/`outline`/`warning-text`/`info`) + `--type-body-sm` label.
- Never colour alone: Online = filled success dot + text; Offline = hollow ring (`--color-presence-offline`) + text; In voice = amber speaker glyph (Mic/Volume2) + `In voice`; In a call = teal Phone glyph + `In a call`; unknown while offline = hollow ring + `Presence unavailable while offline`.
- Mute/deafen are separate mic-off/headphone-off icons + label and never change presence text.
- Accessible label example: `Avatar for SilverGoat, Online`.

### 2.7 Badge / Pill

- **Shape:** `--pill-radius: var(--radius-full)` with `--pill-pad-x` and `--type-label-sm` text (or `--type-mono` for numeric counts/timers). Background `--pill-bg` (`surface`), 1 px `--pill-border` hairline, `--color-on-surface-variant` text.
- **Count pill (unread/requests):** carmine `#C82838` background with white `--color-on-primary` mono text (5.50:1), e.g., `Requests 1` or channel unread `3`; accessible name `3 unread messages` / `1 pending request`. Counts cap display at `99+`.
- **Status pill:** e.g., `HD Video` (mono 12/500, `surface-low`/hairline, `on-surface-variant`), `Speaking`/`Listening`/`Muted` inline text beside roster avatars (Muted text uses `--color-error` plus MicOff icon + label; never colour alone), `Coming later` disabled badges (muted surface, hairline, no fake interactivity), `Owner`/`Admin` role badges (text + optional lock/shield icon; never colour-only).
- **Unread dot:** 8 px `--color-brand` (`#C82838` dark / `#C82838` light; on dark brand fill passes 3:1 non-text) in channel rows with `role="status" aria-label="Unread"`; active channel uses a 6 px carmine dot beside the label.
- Never use pills for standard buttons/inputs; count pills are not interactive.

### 2.8 Tabs

- **Segmented tabs (auth `Sign In | Create Account`):** `role="tablist"` `aria-label="Authentication mode"`, container grid 2 columns, `--tabs-track-bg` (`surface`), 8 px outer radius, 4 px padding, two `role="tab"` buttons 6 px radius (`--radius-sm`) at 44 px touch height; selected: `--tabs-item-active-bg` (`surface-highest`), `--tabs-item-active-fg` (`on-surface`), `aria-selected="true"`, roving `tabindex`; unselected `--tabs-item-fg` (`on-surface-variant`), hover `on-surface`. Arrow Left/Right/Home/End switch tabs; Enter/Space activates. Export visuals use pill-shaped segment items; the 6 px item on an 8 px track is the accessible compact variant — if the pill look is used, keep 44 px height and same tokens.
- **Underline filters (mobile Friends):** horizontal text row `People / Online / Requests / Blocked` in the 56 px header strip; active tab uses `--type-label` `on-surface` + 2 px carmine bottom border (`--tab-underline`), inactive `--type-body-sm` `on-surface-variant`. Same `role="tablist"` semantics; horizontally scrollable at 320 px.
- **Sidebar text filters (desktop Friends):** vertical list rows (see 2.20) with `aria-current="page"` rather than tab roles; selected row = `surface-highest` + 6 px carmine dot + `--type-label`; counts in mono on the right; Requests count uses carmine pill.
- **Dialogs/community settings tabs:** underline tabs (`General`, `Invites`, `Members`, `Channels`) in `--type-label`; 2 px carmine active underline; no pill segments for settings navigation.

### 2.9 Tooltip

- Delay 400 ms hover / immediate on keyboard focus; `role="tooltip"` linked by `aria-describedby`; max ~240 px; `--type-body-sm`; `--tooltip-bg` inverse surface, `--tooltip-fg` inverse text, `--tooltip-radius` 6 px, padding 6–8 px 10 px; no arrow required; never contains essential-only information or interactive content; Esc dismisses.

### 2.10 Dialog / Modal & ConfirmDialog

- **Modal:** portal at `--z-dialog`, scrim `--dialog-scrim` (`rgba(0,0,0,.64)` dark / `rgba(33,32,28,.36)` light; no blur), centered with 16–48 px viewport margin, `--dialog-bg` `surface-low`, 1 px `--dialog-border` hairline, `--dialog-radius` 16 px, `--dialog-pad` 24 px; widths `--layout-dialog-sm` 420 / `md` 560 / `lg` 720 px. Entry 200 ms opacity + 4 px translate/0.98 scale, exit 140 ms; reduced motion instant. No shadow.
- **Anatomy:** header with `--type-title-lg` title (or `--type-headline` for large settings) + close IconButton (`X`, aria-label `Close`); optional description `--type-body-sm`; body scroll area `overscroll-behavior: contain`; footer actions right-aligned (stack full-width on Android, primary last in tab order? DOM order: Cancel then primary; visual row right-aligned).
- **Behavior:** `role="dialog" aria-modal="true"`, `aria-labelledby` title, `aria-describedby` description when present; focus moves to first meaningful element or heading (`tabindex="-1"`), Tab/Shift+Tab trapped, Esc/scrim close equivalent to Cancel unless destructive confirm busy; on close focus returns to invoker. Long content body scrolls, header/footer fixed. Destructive confirm: title names the object/question, body states consequence, initial focus on **Cancel**, confirm button uses `danger` variant with explicit verb (`Delete community`, `Kick`, `Delete message`, `Rotate code`, `Block`, `Sign out` in future Settings), no confirm on Phase 1 header Sign Out.
- **ConfirmDialog variants:** default 420 px; `destructive` uses an error icon in `--color-error` + danger button; optional text-confirmation field (delete community) using a standard input with label `Type "{community}" to confirm`, confirm disabled until the exact name matches; action-specific labels from UX_SPEC §6.4.

### 2.11 BottomSheet (Android)

- Triggered by mobile overlays (profile summary, message long-press actions, community switcher, join community, account/voice sheet). `role="dialog" aria-modal="true"`; scrim `--color-scrim`; panel `--sheet-bg`, top radius 16 px (`--sheet-radius`), hairline top border, max-height 80vh, padding 16 px + bottom safe-area; non-interactive grabber 36×4 px `--sheet-handle-bg` (`aria-hidden`). Slide-up 200 ms ease-enter / 140 ms exit; reduced motion instant. Focus moved inside and trapped; Close button and `aria-label` present; Back/scrim/swipe-down/Esc close unless a busy destructive confirmation blocks.

### 2.12 Menu / DropdownMenu

- Trigger `aria-haspopup="menu"`, `aria-expanded`; menu portal at `--z-menu`, `--menu-bg` (`surface-low`), 1 px `--menu-border`, `--menu-radius` 12 px, 4 px padding, min-width 180 px, max-width 280 px; items 36 px desktop / 48 px touch, radius 8 px, hover/focus `--menu-item-hover-bg` (`surface-high`); `--type-label`? use `--type-body-sm` or `--type-label` for action text; destructive items coloured `--color-error` with icon; disabled items muted with reason tooltip. `role="menu"`/`menuitem` (or `menuitemradio`), arrow keys move, Home/End, Esc closes and returns focus to trigger, type-ahead optional; open/close 120 ms opacity/2 px translate, reduced motion instant. No nested submenu deeper than one level in v1.

### 2.13 Toast

- Global region bottom-center desktop / above bottom bar Android, `--z-toast`, `role="status"` polite (errors use `role="alert"` only when essential and also persisted inline elsewhere). `--toast-bg` (`surface-high`), 1 px `--toast-border`, `--toast-radius` 12 px, padding 10–12 px 14–16 px, optional leading icon, `--type-body-sm`, max-width 420 px; auto-dismiss 3 s (errors 5 s or manual Dismiss), pause on hover/focus; no action except optional single text action; appear/disappear opacity + 4 px, reduced motion instant. Copy per UX_SPEC §6.4 (`Back online.`, `Invite code copied.`, `Switched to Lounge.`, etc.).

### 2.14 CommunitySwitcher

**Location:** top of the single 256 px sidebar on workspace, Friends and voice screens.

- **Trigger:** rounded 8 px button (36–44 px height) containing a 28 px rounded-6 px community monogram badge (`--community-badge-bg` `surface-highest`, initials `--type-label-sm` 600), community name in `--type-title-md` `on-surface`, trailing `ChevronDown` 16 px `on-surface-variant`; padding 4 px 8 px; hover `surface-high`; `aria-haspopup="menu"` / `aria-expanded`; accessible name `Switch community, {name}`. On Friends/voice-mock screens where the export shows only the community badge/name, it is the back/switch affordance to the channel workspace.
- **Menu (portal, 224–256 px):** list of the user's communities with 28 px badges, active checkmark; **Join with code** action; **Friends** entry (when not already on Friends); **Create community** only if/when supported by backend (omit in v1 — v1 supports join-by-code only); divider; **Profile / Settings** entry (opens Profile dialog / Settings per phase); **Sign out** (LogOut icon; direct sign-out in Phase 1, confirmation in future Settings). No server rail.
- **Mobile:** community name is a button in the 56 px top bar; tapping opens the sidebar drawer or the community-switcher bottom sheet containing the same list + Join with code + Friends + Profile + Sign out.

### 2.15 ChannelRow

**Location:** sidebar `Channels` nav (desktop), Communities root list (mobile).

- **Anatomy:** full-width button/link row, min-height `--sidebar-item-h` (36 px desktop / 48 px touch), radius `--sidebar-item-radius` 8 px, padding 0 12 px (`--sidebar-item-pad-x`), flex row `[6 px dot slot][icon?][name]...[trailing count/unread]`, gap 8 px. Text: inactive `--sidebar-item-fg` `--type-body` 15/400; active `--sidebar-item-fg-active` `--type-label` 14/600 on `--sidebar-item-bg-active` (`surface-highest`) with a 6 px carmine dot before the name (`aria-current="page"`). Text channels use no leading icon (plain names: `general`, `match-clips`, `patch-notes`); voice channels use a 16 px Lucide mic/volume glyph + name (`lounge`) + mono participant count (`2`) on the right. No `#` prefix, no two-digit numbers, no all-caps headers (`Text Channels` / `Voice Channels` are omitted in the export; if grouping is needed for long lists, use a quiet `--type-body-sm` sentence-case label, never uppercase tracking).
- **Unread (text):** trailing 8 px carmine dot (`--sidebar-unread-size`) with `role="status" aria-label="Unread"`; when unread count is available, show count pill or accessible name `3 unread messages`; hover/active shows `surface-high`/`surface-highest`.
- **Voice count:** right-aligned `--type-mono` 12/500 `on-surface-variant`, tabular; accessible name e.g., `lounge, voice channel, 2 people connected`. No stacked avatars in the row on desktop (they live in the On Air card); mobile may show initial stack in the channel list per UX.
- **States:** default, hover (`surface-high`, `on-surface`), active/selected (`surface-highest` + dot + weight), unread dot, voice occupied count, disabled/offline (cached channels remain selectable for reading; joining voice disabled elsewhere), focus-visible ring. Roving tabindex within the channel list (single tab stop; Up/Down moves).

### 2.16 OnAirCard

**Purpose:** pinned “On Air” voice-room summary at the bottom of the sidebar when the user is connected to (or the community has) an active voice room.

- **Anatomy:** card `--onair-card-bg` (`surface-high`), 1 px `--onair-card-border` hairline, 12 px radius, padding 12 px, gap 8 px. Row 1: 8 px success dot (`--onair-dot-size`) + room name in `--type-title-md` (`lounge`) + right-aligned mono `2 in room` (`--type-mono`, `on-surface-variant`). Row 2: overlapping 24 px avatars (26 px? 24 px with 2 px cutout ring `surface-high`, `-space-x-1.5`) on the left; right-aligned carmine `Join` small button (`--button-font-sm`, height 28–32 desktop / 40 touch, 8 px radius; accessible name `Join Lounge`) when not connected, or **Leave** (carmine/tonal consistent) when self is connected? Per export the sidebar card shows `Join`; when already connected, replace `Join` with a quiet `Connected` status + `Leave` action and keep mute/deafen controls in the voice room/control bar. Never use `ON AIR` jargon; copy stays `lounge`, `2 in room`, `Join`.
- **Mobile:** replace with the 44 px pinned strip above the composer (`lounge · 2 in room` with success dot + `Join` text/button in `--color-accent`), or mini-bar with mute/deafen/leave while connected (2.23).

### 2.17 SidebarFooter (SelfRow)

- Quiet row at the bottom of the single sidebar (below On Air card on workspace; standalone on Friends/voice sidebar): left = 28 px circular avatar + username (`batman`) in `--type-body-sm` `on-surface`; right = tiny Meet V mark 20 px + `Vimto` wordmark 15 px Instrument Sans 800 (or a settings/menu IconButton where account actions are not in the community switcher). Whole self row is a button opening the Profile/Settings dialog/menu (accessible name `Open profile and settings for {display name}, @{username}`); hover row `surface-high` 8 px radius. On mobile it lives inside the navigation drawer.

### 2.18 MessageRow

**Anatomy (editorial stream, not bubbles):**
- Row: `<article>` flex top, gap `--message-avatar-gap` 12 px, padding 4 px 0 (`--message-row-pad-y`), no bubble/fill/shadow. Avatar 32 px circle (`surface-highest`, initials `--type-label-sm` 600) at top-left, aligned with the author line (`margin-top: 2 px`).
- Header line: flex baseline space-between gap 12 px; author display name in `--type-title-md` (`on-surface`, weight 600 — **neutral colour, never role-coloured**); timestamp/time in `--type-mono` `on-surface-variant`, `tabular-nums`. Desktop timestamp: right-aligned, opacity 0 until row hover/focus-within (still exposed to assistive tech; never `display:none`); mobile timestamp always visible on the right. Optional edited marker `(edited)` in `--type-body-sm` muted; role badges use text pills (Owner/Admin) with icon, never colour-only.
- Body: `--type-body` 15/22 `on-surface`, `text-wrap: pretty`, whitespace preserved, links `--color-accent` underlined on hover; inline code in mono 90% size on `surface-high` radius 4; code blocks quieter card 12 px radius; max width inherits stream.
- Grouping: consecutive messages from the same author within 7 minutes may omit avatar/name (keep time on hover/always mobile) with a compact 15 px row; day changes insert DateDivider.
- Hover/focus actions: quiet inline IconButtons/actions in the row’s top-right (Copy, More actions / Delete own) using 28 px desktop / 44 px touch, `surface-high` hover, no overlay card. A visible **More actions** button is always reachable by keyboard (`focus-within` reveals same actions); Shift+F10/ContextMenu opens same menu; long-press Android opens action BottomSheet (View profile, Copy text, Delete message for own) with a visible More button alternative.
- **States:** sending = timestamp replaced by `Sending…` + subtle static/spinning indicator (no skeleton shimmer); failed = `Not sent` row in `--color-error` with `Retry` and `Remove` quiet buttons (message not restored to composer); deleted = tombstone (2.19); grouped/compact; highlighted/anchor on jump (no animation or 1 s surface-low wash).
- **Accessibility:** list `role="list"`/`listitem` (or log per platform); article labelled by author and full date/time; timestamp `<time datetime>` with accessible full date; author name, edited marker, pending/failed/deleted text in accessibility tree; no live announcements of full bodies while typing (see UX_SPEC §7.4).

### 2.19 DateDivider, TypingIndicator, Tombstone, NewMessagesButton

- **DateDivider:** 1 px `--color-outline-variant` rule across the stream with a centered text label `Today` / `Yesterday` / `21 December 2026` in `--type-body-sm` 13 px `on-surface-variant` (sentence case, NOT uppercase mono, no chip background; export explicitly has no heavy Today divider; a quiet rule+label is optional at day boundaries).
- **TypingIndicator:** row aligned under messages: three 4 px dots in `on-surface-variant` animating opacity 0.35→1 staggered 150 ms (static 45% under reduced motion) + `Jo is typing…` in `--type-body-sm` muted; `aria-live="polite"` announcement throttled (`Jo is typing`); never changes presence. Dots are plain circles, not droplet/brand motifs.
- **Tombstone:** replaces body in place: muted `This message was deleted.` in `--type-body-sm` italic? avoid italics for meaning: use regular muted text with Trash2 16 px icon; slot and elapsed time preserved; `aria-label="Message deleted"`; no author actions; live region announces deletion.
- **NewMessagesButton:** floating rounded pill (full radius allowed as floating chip) at bottom-center of message list: `surface-high` bg, hairline border, `--type-label` text `New messages` + `ArrowDown` 16 px, carmine unread dot optional; height 36 desktop / 44 touch; 120 ms opacity; auto-hides on scroll to bottom; accessible name `Jump to new messages`.

### 2.20 FriendsFilterList

- **Purpose:** left navigation inside the single sidebar when Friends is active (also top filter strip on mobile).
- **Desktop rows:** `People` (all friends count, mono right `4`), `Online` (count mono right `2`), `Requests` (incoming pending count in a carmine count pill, e.g., `1`), `Blocked`. Each row min-height 36 px (48 touch), radius 8 px, padding 12 px; inactive `on-surface-variant` `--type-body`, hover `surface-high` `on-surface`; active `surface-highest` `--type-label` `on-surface` + 6 px carmine dot before label (`aria-current="page"`), count on the right `on-surface` mono. Count pill: carmine bg `#C82838`, white mono text, full radius, padding 2 px 6 px.
- **Header above filters:** community badge + name trigger (28 px badge) linking back to the channel workspace / opening switcher; no separate Friends heading in sidebar (content header owns `Online`/`People`/`Requests`/`Blocked`).
- **Mobile strip:** under the 56 px `Friends` top bar, 4 text filters in a horizontal row with `--tab-underline` active carmine 2 px underline; inactive `--type-body-sm` muted; wrapping not allowed; scroll if necessary; 44 px touch height.
- **Keyboard/ARIA:** `<nav aria-label="People filters">`; desktop rows are links/buttons with `aria-current="page"`; mobile uses tablist semantics or links with `aria-current`. Counts included in accessible names (`Requests, 1 pending`).

### 2.21 AddByUsernameCard

- **Purpose:** send a friend request by exact Vimto username.
- **Anatomy:** rounded 12 px card (`surface-low`, hairline, padding 16 px mobile / 24 px desktop, gap 12 px). Heading `Add by username` in `--type-title-md`; helper `Send a friend request using their Vimto handle.` in `--type-body-sm` muted. Form row: flex gap 8 px; input flex-1, `surface-lowest`, 8 px radius, accessible 1 px outline border, mono (`--input-mono`) with placeholder `@username`, `aria-label="Friend username"`, `autoComplete="off"`, `autoCapitalize="none"`, `spellCheck={false}`; carmine primary button `Add Friend` (`--type-label`, padding 16 px / 8 px vertical; mobile compact label `Add` with accessible name `Add Friend`, 44 px touch, input and button may stack full width at ≤360 px).
- **States:** idle (button enabled only when non-empty? Export shows active; keep enabled when non-empty, otherwise disabled or shows validation on submit per UX), sending (`Sending request…` busy, input read-only), success replaces form with inline success panel `Request sent to @{username}.` + `Done` button (and adds outgoing row to Requests), errors inline under input: unknown username `No Vimto user with that username.`, self `You can't add yourself.`, already friends, already sent, blocked; offline helper `You're offline. Reconnect to manage friends.` with disabled submit. Inline errors use `role="alert"` + `aria-describedby`.

### 2.22 FriendRow, FriendRequestRow, BlockedRow

- **FriendRow:** `surface`/transparent full-width row, padding 12 px 8 px (`--friend-row-pad-y/x`), radius 8 px, hover `surface-low`; rows separated by 1 px `--friend-divider` (`outline-variant`) via list `divide-y` (no cards). Left cluster gap 12 px: 36 px avatar + 10 px presence dot with 2 px cutout ring; name cluster: display name (`--type-title-md` 600 `on-surface`) + `@username` in `--type-mono` muted on the same baseline (wrap on narrow), status line below (`--type-body-sm` muted): `In lounge`, `Online`, `Offline · Last seen 2h ago`, `In a call`. Right actions: quiet text buttons `Voice`, `Video`, `Remove` (`--type-label` 14/20 600, `on-surface-variant`; hover `on-surface`; `Remove` hover `--color-error` with Trash2/UserMinus icon; opacity 80% default → 100% hover on desktop, always visible mobile). Mobile shows `Voice` and `Video` text actions only; row tap/open profile via identity button. Unavailable call actions use `aria-disabled="true"` + reason appended to name + tooltip; activating announces reason.
- **FriendRequestRow (Requests filter):** 36 px avatar (no presence guaranteed) + name + `@username` mono + `Wants to be friends` (`body-sm` muted) for incoming, actions **Accept** (carmine primary small/medium) + **Decline** (secondary/ghost, not danger); outgoing shows `Request sent` with Clock icon + **Cancel request** ghost/secondary. Busy states show spinners in activated button and disable siblings; row remains until success.
- **BlockedRow:** 36 px avatar + name + `@username` mono + helper/status; action **Unblock** secondary/ghost with confirmation-free action + toast; optional overflow. No call/voice/video actions.
- **Presence groups:** optional quiet heading like `Online` / `Offline — 1` in `--type-body-sm` sentence case (not all-caps tracked overline); each row still carries full presence text.
- **Accessibility:** identity button labelled `Open profile for {display name}, @{username}, {presence}`; call buttons `Call {display name}` / `Video call {display name}` (visible `Voice`/`Video` labels may differ from accessible action name or match: accessible name `Call SilverGoat`); unavailable reason appended; focus order identity → Voice → Video → Remove/More.

### 2.23 VoiceRoster, VoiceParticipantRow, VoiceControls, VoiceMiniBar

- **Desktop voice room:** single 256 px roster sidebar (`--voice-roster-w`, `--voice-roster-bg` stage surface `#191918`, right hairline) + full flexible voice stage/main canvas. Header: 8 px success dot + room name (`lounge`) in `--type-title-md` + right-aligned elapsed timer `00:14:32` in `--type-mono` tabular, or status label while disconnected. Roster rows (`section aria-label="Participants"`): `surface-high` rounded 12 px for the active/speaking participant, transparent otherwise; padding 8 px (`gutter-sm`), gap 8 px; 32–40 px avatar + name (`--type-title-md`) + status line (`--type-body-sm` muted): `Speaking`, `Listening`, or `Muted` (`--color-error` + MicOff icon, label present). Speaking avatar gets a 2 px success ring with 2 px offset (`outline: 2px solid var(--color-success); outline-offset: 2px`; static under reduced motion; slow 2 s pulse only while speaking) and the visible `Speaking` label. Muted/deafened use mic-off/headphone-off icons + text; never only colour. `You` marker when self.
- **Quiet room controls (bottom of roster sidebar):** rounded 12 px container `surface-high` + hairline, padding 8 px; 36 px (44 touch) square ghost controls: Mute (`Mic`/`MicOff`, `aria-label` `Mute`/`Unmute`, muted state `--color-error` icon + text/tooltip), Deafen (`Headphones`/`HeadphoneOff`, `aria-pressed`), and carmine `Leave` button (`--button-primary-bg`, `--button-primary-fg`, `--type-label-sm`, padding 12 px/6 px; accessible name `Leave lounge`). Labels remain plain: `Leave` ends voice-room audio; `End Call` is only for 1:1 calls.
- **Voice stage (not connected):** centered state with room title, short explainer `Join to talk. Your microphone is only used while you're connected.`, participant roster/empty state, primary CTA **`Join Lounge`** (e.g., `Join {room}`; compact `Join voice` acceptable in helper copy but visible button uses `Join {room}` per export), or **`Switch here`** when connected elsewhere; mic permission is requested only after this action. While connecting: `Requesting microphone access…` / `Connecting…` + `Cancel`.
- **Connected mobile:** 56 px top bar with success dot + room name + mono timer + compact carmine `Leave` button; scrolling roster rows as cards (`surface-low`, 12 px radius, hairline, 40 px avatar with speaking ring, name/status); PiP self-view optional for calls; bottom fixed controls (`surface-low`, top hairline) with circular 44 px Mute/Deafen/Camera as relevant + carmine `End`/`Leave` pill.
- **VoiceMiniBar (mobile, browsing other screens while connected):** 44–56 px strip docked above bottom safe-edge/tab area: left expand button (≥44 px high) with success dot/icon + `lounge · 2 in room` (`body-sm`), right 44 px icon buttons Mute/Deafen and Leave (`PhoneOff`/`X` with accessible names `Mute`, `Deafen`, `Leave lounge`; Leave uses error/carmine accent); `aria-label="Voice controls for lounge"` opens expanded sheet/list with same rows and large controls. Reconnecting swaps status `Reconnecting voice…` with spinner, disables Mute/Deafen, keeps Leave active. Back/Esc closes sheet without leaving voice.
- **Accessibility:** roster `section` labelled; speaking/muted/deafened announced via text; toggle semantics as UX_SPEC §7.4; audio is never required to know state.

### 2.24 CallOverlay

**Purpose:** app-modal 1:1 voice/video call experience.

- **Overlay:** portal at `--z-call`, fixed full-viewport opaque dark stage `--color-stage-bg` `#111110` in both themes; no shell interaction. Incoming/outgoing use a centered card/column (max `--stage-max-w` 560 px; `--stage-card-bg` `--stage-card-radius` 16 px, hairline `--stage-card-border`) or borderless centered column on mobile; active calls use full-bleed stage with safe-area padding.
- **Incoming (`incoming`, voice or video):** stage with a 112 px circular avatar (`--call-avatar-lg`, `surface-high`, initials Instrument Sans 700 32 px) wrapped by a slow 2 s success breathing ring (static under reduced motion); caller display name in `--type-headline` on stage text, `@username` in `--type-mono` stage-secondary, copy `Incoming voice call` / `Incoming video call` in `--type-body`, and two ≥48 px buttons side-by-side: **Decline** = `danger` button (PhoneOff + label; dark `#93000A`/`#FFDAD6`, light `#BA1A1A`/white; icon + explicit verb) and **Accept** = carmine `primary` (Phone/Video + label). At ≤320 px stack Accept above Decline full-width if each button would be <120 px. No close X, no scrim dismiss; Esc/Back ignored. Initial focus heading container; Tab → Decline → Accept.
- **Outgoing (`outgoing`):** same stage/card, caller avatar/name, copy `Calling {display name}…` → `Ringing…` + subtle progress indicator (static/rotating under reduced motion), single `secondary` **Cancel** (PhoneOff; neutral, not danger). 30 s timeout → `No answer`; Esc/Back/Cancel cancels. Initial focus heading; Tab reaches Cancel.
- **Connecting:** peer avatar + `Connecting…` + neutral spinner; single carmine **End Call** pill (consistent with the export call controls; media toggles hidden until ready). Esc/Back ignored; focus stays on heading/End Call.
- **Active voice call:** centered opaque card/column (no overline ornament): remote 112–160 px avatar with success speaking ring, status line `Connected · 02:14` in `--type-mono` tabular, remote name in `--type-headline` on stage text, `Speaking` label when audio is detected (ring static under reduced motion), optional `You are muted` line. Controls: circular 44 px stage controls on `surface-high` (`--call-control-bg`, `--call-control-size`) for **Mute microphone** (`Mic`/`MicOff`, `aria-pressed` = muted, visible/accessible status `You are muted`; neutral pressed surface `surface-highest`, never error/carmine) and a carmine pill **End Call** (`PhoneOff` + label, height 44–48 px, radius full) using `--button-primary-bg`/`--button-primary-fg`. No camera control in voice calls.
- **Active video call:** remote video fills viewport over dark stage `object-fit: cover`; remote camera off shows 112 px avatar + `{Name}'s camera is off` on `--color-stage-surface`; header (remote name, `1:1 Call · 04:18` mono, `HD Video` pill or `Connected · 02:14`) and bottom control bar sit over a neutral functional ink scrim (no coloured gradient/blur). Local self-view PiP: 192×? desktop (`--call-pip-w` 192 px, 16/9) / 120 px mobile (3/4), mirrored, `--call-pip-bg` `surface-high`, 1 px stage border, 12 px radius, `aria-hidden` decorative; shows local video or `Camera off`/`You` placeholder. Bottom controls: `inline-flex` pill container `surface-low` + stage hairline (radius full) holding 44 px circular stage controls **Mute microphone**, **Camera** (`Video`/`VideoOff`, `aria-pressed` when camera on, visible/accessible `Camera off` when off), and carmine pill **End Call** (`End` compact mobile with accessible name `End Call`; taller 48 px). Tooltips describe next action (`Turn camera off`/`Turn camera on`).
- **Reconnecting:** keep active layout; show opaque status chip/line `Reconnecting call…` + neutral progress; media toggles disabled with explanation, End Call active; 10 s then ended(connection-lost).
- **Ended/dispositions:** centered text on stage: `No answer` (auto-dismiss 2 s), `Call declined`, `Unavailable` + helper `@{username} is offline.` / `@{username} is on another call.`, `{Name} ended the call.` (1.5 s), `Call ended — connection lost.` (persist/Close + 2 s when triggered from alert). Close optional; focus returns to invoker.
- **Permission alerts:** internal stage alert with `Try again` / `Close`; video camera denied offers `Continue voice only` + `Try again`; copy from UX_SPEC §6.4. Mic denied declines call.
- **Accessibility:** `role="dialog" aria-modal="true"`, `aria-labelledby` peer/call heading, `aria-describedby` state; initial focus heading (incoming/outgoing) or first control/heading active; focus trapped; Esc/Back ignored for incoming/active/reconnecting, cancels outgoing; scrim click never ends; live region announcements `Incoming voice call from {name}`, `Calling {name}`, `Ringing`, `{Name} accepted the call`, `Connected`, `You are muted`, `Reconnecting call`, `Call ended — connection lost`; do not announce duration each second; touch targets ≥48 px (44 minimum) with ≥12 px gaps; safe-area insets on mobile; captions/transcripts out of scope (no fake CC).

### 2.25 AuthCard & Profile/Settings composition

**AuthCard (A2/A3, login + register):**
- **Canvas:** `--color-bg` (`#111110` dark / `#FDFDFC` light), centered column `max-width: var(--auth-card-max-w)` 448 px, padding 24 px (mobile: no card background, page padding 16 px, min-height 100dvh centred, top/bottom safe areas).
- **Card (desktop ≥768):** `--auth-card-bg` (`surface-low`), 1 px `--auth-card-border`, `--auth-card-radius` 16 px, `--auth-card-pad` 24 px, flex column gap `--auth-card-gap` 16 px; flat, no shadow.
- **Header:** centered **MeetVMark + `Vimto` lockup** (48 px mark + 34 px Instrument Sans 800 wordmark, 14 px gap dark/light tokens), followed by heading `Welcome back` in `--type-title-lg` (or `--type-headline`? export uses title-lg 18/24 600 for `Welcome back`; use `--type-title-lg` for in-card heading and `--type-headline` for optional editorial welcome if desired; keep export: title-lg) and subcopy `Sign in to your communities and friends` in `--type-body-sm` muted. Mobile lockup uses 32 px mark + 26 px wordmark, 12 px gap.
- **Segmented tabs:** `Sign In | Create Account` (see 2.8); switching tabs changes the card in place without page reload and moves focus to the first field (or heading on touch) while preserving shared username if typed when switching to Create Account. Do not show registration-code field on the Sign In tab (export mock shows all fields stacked; product rule separates Login and Register — note contradiction in report).
- **Sign In form:** fields in order `Username` (placeholder `samuel`, `autoComplete="username"`, lowercased), `Password` (show/hide IconButton inside, `autoComplete="current-password"`, placeholder `Enter your password`), then full-width carmine primary **`Sign In`** (`Signing in…`), with a quiet text link `Create an account with a registration code.` that switches to the Create Account tab. No "Remember me". Inline notices (success/expired/signed out/offline) appear above the form in a quiet tonal band: info/neutral `surface-high` + hairline; errors use `--color-error` icon/text on `--color-error-container` or flat inline. Every notice includes icon + text with `role="status"` or `role="alert"`; never a modal for form outcomes.
- **Create Account form:** subcopy `Vimto is invite-only. You'll need a registration code to join.`; fields in order: **Registration code** (required; mono field, uppercase display convenience, `autoComplete="off"`, `autoCapitalize="characters"`, `autoCorrect="off"`, `spellCheck={false}`, helper `Ask the person who invited you for a code.`; label product copy "Registration code" even though mock labels generic `Invite Code (new accounts)` — align to product terminology, note in report), **Username** (helper `3–32 characters. Lowercase letters, numbers, periods, and underscores. This is how friends find you.`), **Display name** (helper `The name shown in chats. You can change it later.`), **Password** (show/hide; helper `At least 8 characters. Up to 128.`), full-width carmine primary **`Create Account`** (`Creating account…`), switch line `Already have an account?` → `Sign In`. On 201 auto-sign-in succeeds → enters app; fallback → Sign In tab with username prefilled and success notice `Account created. Sign in to continue.` (Password focused desktop, heading touch). Duplicate username adds follow-up link `Already yours? Log in instead`.
- **Browser preview note:** below card, `--type-body-sm`/`--type-mono` muted + Info icon, max 46ch centered, no box: `Browser preview: sign-in works, but your session ends when you reload this page.` (shown only when not Tauri).
- **States:** idle, field validation (error text + icon + `aria-invalid` + border), submitting (button spinner, fields read-only), 401 `Incorrect username or password.` focused Password, 403 invalid code, 409 username taken, 429 countdown-disabled warning alert, offline, server error, success notices. Field labels always visible. Initial focus: Username on Sign In desktop (Password when prefilled fallback); Registration code on Create Account desktop; heading on touch. No password manager blockers; native autocomplete attributes.

**Phase 1 authenticated placeholder composition (current shipped behavior, Modern Cordial restyle):**
- Canvas `--color-bg`; top masthead with a small Meet V + `Vimto` lockup on the left; right user block: 40 px circular avatar, display name, `@username` in mono, and a quiet error-tonal/ghost **Sign out** button (`LogOut` icon, direct with no confirmation dialog in Phase 1, ≥44 px touch). Below, two flat cards (`surface-low`, 12 px radius, hairline, padding 24 px; stacked on mobile): **“You’re in” membership card** with heading `You're in` in `--type-headline`, body `Your account is ready, {display name}. Communities, text channels, and voice are arriving in later phases — there is nothing to join or send yet.`, and a hairline-divided list `Communities`, `Messaging`, `Voice` (Instrument Sans labels, no numbering) each with a quiet `Coming later` pill (neutral surface, muted text + Clock/Lock icon, not colour-only); **Profile card** with heading `Profile` in `--type-title-lg`, helper `Signed in as @{username}. Usernames can't be changed in this release.`, fields Display name / Bio (mono counter `{n} / 280`) / Avatar URL, status bands, **Save changes** carmine primary (`Saving changes…`), **Discard changes** ghost/secondary, inline `Profile updated.` status band (`role="status"`, Check icon + `--color-success-text` on `surface-high` with hairline; not a toast), errors inline (`--color-error` icon + text). Colophon footer: hairline top border, mono server line `Server: checking…` / `Server: connected` + version / `Server: unreachable` + `Retry` ghost button; browser memory note in `--type-body-sm` muted with an Info icon. No motif glyphs, no numbering, no stamps.

### 2.26 InviteCodeDisplay / CopyField

- **Community invite code box:** `surface-lowest`/`surface-low` rounded 12 px (`--radius-lg`), 1 px hairline (outline-variant) or `--border-control`, padding 12–16 px, code in `--type-mono` 12/16 500 tracked/grouped (`VIMT-7K2Q-9XPD`), selectable text, right-aligned Copy IconButton (Copy→Check for 2 s, aria-label `Copy invite code`, live region `Invite code copied.`). Inline confirm rotation via `Rotate code` error-tonal/ghost button with RotateCw + label + confirm dialog; no stamp.
- **Join community dialog:** field label `Invite code`, placeholder `e.g. VIMT-7K2Q-9XPD`, mono input uppercase convenience, helper `Enter the invite code you were given.`, actions `Cancel` ghost + `Join` carmine primary (`Joining…`).

### 2.27 EmptyState, ErrorState, Skeleton

- **EmptyState:** centered column max-width 420 px; optional Lucide icon 28–32 px inside a 56–64 px quiet `surface-low`/`surface-high` circle or plain (no seal/measure/droplet); title in `--type-title-lg` (page) or `--type-title-md` (section) `on-surface`; body in `--type-body-sm` `on-surface-variant`, max 40–46ch; action row with carmine primary button (`Join with code`, `Join voice`/`Join {room}`, `Add Friend`) and optional ghost/secondary; page variant sits on `--color-bg`, vertically centered with generous top padding; Android actions full-width 48 px stacked 8 px gap. Copy from UX_SPEC §6.3 unchanged. No decorative numbering, no seals/drop art, no icon disc with motif.
- **ErrorState:** flat panel or centered column; inline icon + title + body + `Try again`/`Retry` primary or secondary; `panel` variant uses `surface-low`, 1 px `--color-error`/hairline border, 12 px radius, padding 16–24 px; offline neutral variant uses `--color-warning-text` WifiOff icon; never colour alone. Full-page load errors use centered `--type-title-lg` + `--type-body-sm` + button.
- **Skeleton:** static tonal blocks in `--skeleton-bg` (`surface-high`) with 8–12 px radius; no shimmer; respects reduced motion (already static); shapes mirror real content (sidebar rows, message avatar+two lines, friend row). `aria-hidden="true"` on skeleton; loading region has `aria-busy="true"` + visually hidden `Loading…` label.

### 2.28 ConnectionBanner / ConnectionStatus

- **ConnectionBanner:** full-width strip below the content header (mobile: below top bar/safe area), background `--banner-bg` (`surface-low`), 1 px hairline bottom border, padding 8–12 px 16–24 px, inline flex with WifiOff/LoaderCircle icon `--banner-warning-fg` for offline (warning amber grade) or neutral spinner for reconnecting; copy `--type-body-sm`: `You're offline — messages will be available when you reconnect.` + optional `Retry` ghost text button; `Reconnecting…` with no Retry; `role="status"` polite. No gradient, no shadow, no pill. Back online: banner unmounts, toast `Back online.` for 3 s. Session expired remains a Dialog: `Your session has expired.` / `Sign in again to continue.` / `Sign In`.
- **ConnectionStatus (desktop footer/server line):** `Server: checking…`, `Server: connected` + `{app} v{version}`, `Server: unreachable` + `Retry`; `--type-mono` muted inline with 14–16 px Check/LoaderCircle/TriangleAlert icon; `role="status"`; no colour-only; not a primary CTA and never blocks auth.

### 2.29 Brand — MeetVMark, Wordmark, Lockup

- **`MeetVMark`:** one inline SVG component with props `size` (`92 | 48 | 32 | 20` → `--logo-size-lg/md/sm/xs`) and `tone` (inherits theme tokens; optional explicit `dark`/`light` for fixed surfaces). Geometry per `BRAND.md` §4 / `DESIGN_TOKENS.md` §3.3: viewBox `0 0 100 100`, tile rect `x=2 y=2 w=96 h=96 rx=24`, left path `M27 27 L50 74`, right path `M73 27 L50 74`, round caps, fill none, stroke widths table by size (V 13/14/15/16, tile hairline 2/3/3/4). Colors via `--logo-tile-bg`, `--logo-tile-stroke`, `--logo-stroke-left`, `--logo-stroke-right`; dark tile `#1E1E1C`/`#2E2E2B`/`#EEEEEC`/`#E5484D`, light `#EEEEEC`/`#D8D6D0`/`#111210`→`#111110`/`#C82838`. Decorative when paired with wordmark: `aria-hidden="true" focusable="false"`; standalone gets `role="img" aria-label="Vimto"`.
- **`Wordmark`:** plain text `Vimto` (standard `i`; **no dot, tittle, or droplet**) in `--type-wordmark` (Instrument Sans 800, -0.03em, line-height 1), colour `--color-on-surface`; props `size` (`auth` 34 px, `mobile` 26 px, `footer` 15 px) and optional `as` heading element. Never uses serif or any serif; no letter-spacing override; no tagline inside the lockup.
- **`Lockup`:** `MeetVMark` + gap `--logo-lockup-gap` 12 px (compact/mobile/footer) or `--logo-lockup-gap-lg` 14 px (desktop auth) + `Wordmark`; inline-flex align centre; accessible name `Vimto` via `aria-label` on the wrapper with inner glyphs hidden from AT when a heading/label would duplicate. Variants: desktop auth 48 px mark + 34 px wordmark; mobile 32 px + 26 px; sidebar footer 20 px + 15 px; large hero 92 px + 34 px. Clear space ≥25% tile size. Never place the mark in a status dot, unread badge, avatar, button icon or decorative watermark; never rotate/recolour/add gradients or effects.
- **App icon:** dark Meet V tile per `DESIGN_TOKENS.md` §3.3 (Windows `.ico` 256/128/64/48/32/16; Android adaptive foreground = V strokes in inner 66% safe zone on `#1E1E1C`).

### 2.30 UserProfileDialog & ProfileEditor (Phase 1 + future Settings)

- **User profile overlay:** desktop centered Dialog 420 px (`--layout-dialog-sm`), mobile BottomSheet full-screen push; 80 px circular Avatar with presence dot, display name in `--type-title-lg`, `@username` mono muted, optional role pill(s) when opened from a member list, presence line (`Online`, `Offline · Last seen …`, `In voice`, `In a call`), bio (`--type-body`) if set, and actions by relationship: friend → carmine **Call** + secondary **Video call** (friend rows may use the export's compact `Voice`/`Video` labels; the profile uses `Call`/`Video call` accessible names) + ghost/danger **Block**; incoming request → **Accept** / **Decline**; outgoing → disabled `Request sent` + **Cancel request**; stranger → **Add Friend** + **Block**; blocked → **Unblock** + helper `Unblocking doesn't restore your friendship.`; self → **Edit profile** opens Settings/Profile. Not-found/removed: ErrorState `This user couldn't be found.` + **Close**. Focus trap, labelled by display name, close returns focus.
- **ProfileEditor (shared Phase 1 card + future Settings → Profile):** avatar preview at 40–48 px circular Avatar (current URL when valid; monogram fallback; no colour picker), read-only username helper `Signed in as @{username}. Usernames can't be changed in this release.`; fields Display name (required 1–64, helper `The name shown in chats.`, error `Display name must be 64 characters or fewer.`), Bio (optional ≤280, helper `Optional. A short note about you.`, placeholder `Tell people a little about yourself.`, counter always visible `{n} / 280` in mono), Avatar URL (optional ≤512, `http(s)` image URL, helper `Optional. A direct image link (http or https, up to 512 characters).`, placeholder `https://…`, error `Enter a full http:// or https:// image URL.`). Actions: **Save changes** carmine primary (`Saving changes…`, disabled until dirty+valid), **Discard changes** secondary/ghost (disabled when clean). PATCHes only changed fields; explicit `null` clears Bio/Avatar URL. Success inline `role="status"` band `Profile updated.` (Check icon + `--color-success-text`, persistent until next edit/discard; not a toast). Errors inline (`You're offline. Reconnect to save your profile.` / `Couldn't save your profile. Try again.` / 429 message). Touch: stacked full-width 48 px buttons, Save above Discard. Future Settings dialog tabs Profile / Account / Voice & video / Notifications & sounds; placeholders disabled with `Coming later` badges; explanatory note `Vimto only notifies you while the app is open. Push notifications for closed-app messages and calls are planned for a later release.`

### 2.31 CommunitySettingsDialog

- **Desktop:** Dialog `--layout-dialog-lg` 720 px (max 92vw/88vh), `surface-low`, 16 px radius, hairline; header community badge + name + Close IconButton; underline tabs **General**, **Invites**, **Members**, **Channels** (General in export settings list; prior docs had Invites/Members/Channels — add General for community name/description read-only or rename if backend lacks; keep copy/roles from UX_SPEC M7). Mobile: pushed full-screen with Back + tab row/segmented.
- **General:** community name (monogram + name; rename only if backend supports — v1 read-only with helper if not editable), member count, owner info; quiet flat rows, no cards.
- **Invites:** `InviteCodeDisplay` block (2.26) + **Rotate code** error-tonal/ghost (RotateCw) + confirm.
- **Members:** search field, role-grouped flat rows (Owner/Admin/Member pills), avatar + presence, overflow Menu for role/kick actions according to viewer role; owner row has lock icon + Owner pill; danger zone (owner only) is a flat `surface-high` block with 1 px `--color-error`/container outline, copy, **Delete community** danger/error-tonal button; confirm requires typing exact community name.
- **Channels:** grouped text/voice rows with icon (Hash/Mic), type label, overflow menu Rename/Delete/Move up/Move down; **Add channel** primary → small dialog with segmented Text/Voice + name field (`Lowercase letters, numbers, and hyphens; 1–32 characters.`) + Cancel/Create channel; delete confirm copy from UX_SPEC §6.4.
- **Behavior:** role visibility per UX_SPEC M7, destructive confirms initial focus Cancel, Esc cancels, focus trap, offline disables controls with helper, errors/skeletons per UX. All tokens flat hairlines/pills; no stamps.

---

## 3. Layout specifications

### 3.1 Desktop shell (≥1024 px)

```text
+----------------------+--------------------------------------------------------------+
| Sidebar 256px        | Main canvas (flex-1, --color-bg #111110 / #FDFDFC)           |
| surface-low #191918  |                                                              |
| hairline right       | Content header: 24px x-pad, 16px y-pad, hairline bottom      |
|                      |   title-lg channel name + body-sm topic | avatar stack + ⌘K search |
| Community switcher   |                                                              |
| Channels (plain rows)| Centered stream: max-w-3xl 768px, 24px x/y padding           |
| ...                  |   Message rows (32px avatar, 12px gap, 15/22 body, mono time)|
| On Air card (if any) |   ...                                                        |
| Self row + wordmark  | Composer card max-w-3xl, 12px radius, surface-low, hairline, 12px pad |
+----------------------+--------------------------------------------------------------+
```

- **Sidebar:** fixed 256 px, `surface-low`, 1 px right `outline-variant` hairline, padding 12 px (`--sidebar-pad`), flex column justify-between, gap 24 px; channel list scrolls independently; bottom block holds optional On Air card + self row. No server rail.
- **Content header:** full-width of main, padding 24 px / 16 px (`--content-header-pad-x/y`), bottom hairline, flex space-between; left title `--type-title-lg` + short topic `--type-body-sm`; right member avatar-stack popover trigger (pill: overlapping 24 px avatars + mono count; opens MemberList dialog/popover, not a permanent column) and search button (`Search` + ⌘K mono). Voice room header may use roster sidebar + stage header.
- **Stream:** centered `min(100%, 768px)` (`--chat-max-w`), `--chat-pad-x/y` (24 px desktop), message gap 16 px (`--chat-message-gap`); composer sits at bottom inside same max-width column. Long content scrolls only inside main body; header/composer fixed.
- **Voice connected:** On Air card in sidebar; voice room screen uses 256 px roster sidebar (replaces channel sidebar) + main stage. On other screens, the compact `Leave`/status lives in the On Air card/sidebar; no full-width bottom voice bar in the export shell (a 44–56 px control strip may dock at the bottom of the main canvas only if needed for mute/deafen access — keep tokens flat).
- **Modals:** centered, min 48 px margin, scrim blocks shell; menus/popovers overlay without layout reflow. Window itself never scrolls in shell; regions scroll independently.

### 3.2 Compact desktop (768–1023 px)

- Sidebar becomes an overlay drawer (`--z-overlay`, width 256 px, scrim) opened from a `Menu` IconButton in the content header; closed by default; state persists for the window session. Content min width 360 px.
- Centered stream padding reduces to 16–24 px; header spacing 16 px; member popover remains a popover/dialog; auth card remains 448 px max; dialogs max 92vw.
- Composer, menus, tooltips behave as desktop; no bottom sheets.

### 3.3 Android mobile (<768 px or coarse pointer + height <480 px)

- **Single pane + stack navigation**; screens push/pop (reduced motion: fade); no split view.
- **56 px top bar** (`surface-low`, hairline bottom, safe-area top): hamburger `Menu` opens sidebar drawer; title `general` + subline `Brawlhalla` (`--type-title-md` + `--type-body-sm` muted) or `Friends`; right: avatar-stack member pill (`SG KE 4`) + Search IconButton for chat; `Friends` top bar has title only; voice room top bar has success dot + `lounge` + mono timer + compact carmine `Leave`.
- **Root navigation:** shared sidebar drawer (community switcher, channel rows, On Air card/Join, Friends, Profile/Settings, Sign out) replaces a bottom tab bar; Friends is reached from the sidebar/drawer and the community switcher. If a bottom tab bar is retained for parity, use flat 56 px + safe area with text/icon and carmine active indicator (no pill).
- **Chat:** message stream full width 16 px padding, timestamps always visible in mono, composer pinned above keyboard/inset (textarea + tool row + carmine Send 44 px high). Long-press or visible More opens action BottomSheet.
- **Friends:** top bar `Friends`; horizontal filter strip (People/Online/Requests/Blocked with 2 px carmine active underline); Add-by-username card 16 px padding; flat divided friend rows with `Voice`/`Video` text actions (≥44 px targets, 8 px gap); tap identity opens profile sheet.
- **Voice/call:** top bar + scrolling roster cards (`surface-low`, 12 px radius, hairline, 40 px avatars with speaking ring, name/status), bottom fixed control bar (`surface-low`, hairline top, safe-area bottom): circular Mute/Deafen/Camera + carmine `End`/`Leave` pill (accessible names full); PiP 120 px width self-view card when video active; when browsing elsewhere, mini-bar docked above safe edge opens voice sheet.
- **Safe areas:** `env(safe-area-inset-*)` on top bars, drawers, sheets, composer, bottom controls; background extends edge-to-edge behind system bars; interactive content never overlaps cutouts.
- **Back order:** close menu/popover/tooltip → close dialog/sheet (Back = Cancel) → pop screen → root moves app to background; call incoming/active ignores Back; outgoing cancels; voice connected Back never leaves voice.
- **Keyboard/IME:** hardware keyboard follows desktop; IME Enter confirms composition; Android inputs 16 px; fixed bars hide when soft keyboard opens except composer; min targets 44×44 px with 8 px separation.

---

## 4. State matrices

### 4.1 Voice connection states

| State | Roster sidebar / stage | Controls | Copy |
|---|---|---|---|
| Disconnected, viewing channel | Room header + participant roster or empty state; primary `Join {room}` | No mic prompt | `Join to talk. Your microphone is only used while you're connected.` |
| Requesting permission | Primary disabled + spinner | Cancel option per UX | `Requesting microphone access…` |
| Connecting | Status row + `Cancel` | Mic not live yet | `Connecting…` |
| Connected | Rows with Speaking ring/text; On Air card / mini-bar; timer on voice screen | Mute/Deafen toggles; carmine `Leave` | `Speaking`, `Listening`, `Muted`, `You are muted` |
| Reconnecting | status line/chip `Reconnecting voice…` + spinner; Mute/Deafen disabled; Leave active | Leave works always | `Reconnecting voice…`; after 15 s `Voice disconnected` + `Reconnect`/`Dismiss` |
| Denied/no mic/error | Inline alert in stage | `Try again` / `Learn how` / `Open settings` as applicable | UX_SPEC §6.4 strings |

### 4.2 CallOverlay states

| State | Kind | Stage content | Controls | Focus/dismiss | Copy |
|---|---|---|---|---|---|
| Idle | — | Not rendered | — | — | — |
| Outgoing ringing | voice/video | Avatar/name on dark stage | `Cancel` secondary PhoneOff | Focus heading; Esc/Back cancels; 30 s timeout | `Calling {name}…` → `Ringing…` |
| Incoming ringing | voice/video | Avatar + slow success ring, name, @username | `Decline` danger + `Accept` primary | Focus heading; Tab Decline→Accept; Esc/Back ignored; 30 s | `Incoming voice call` / `Incoming video call` |
| Permission alert | both | Alert inside stage | `Try again` + `Close`; camera: + `Continue voice only` | Focus alert/heading; Esc/Close if call not placed | UX_SPEC §6.4 strings |
| Connecting | both | Avatar/name + spinner | `End Call` carmine/error-tonal | Esc/Back ignored; heading focus | `Connecting…` |
| Active voice | voice | Centered card: 112–160 px avatar, ring when speaking, name, `Connected`, duration mono, speaking label | Mute circular (aria-pressed, neutral) + carmine pill `End Call` | Heading then controls; Esc/Back ignored | `Connected` / `02:14`; `You are muted`; `Speaking` |
| Active video | video | Full-bleed remote video or avatar `{Name}'s camera is off`; header name + `1:1 Call · 04:14`/`HD Video`; PiP self-view | Circular Mute + Camera toggles (neutral, aria-pressed) + carmine `End Call` | Same; self-view aria-hidden | `Connected · 02:14`; `Camera off`; `You are muted`; `HD Video` |
| Reconnecting | both | Active layout + status `Reconnecting call…` | End Call enabled; Mute/Camera disabled | 10 s then ended(connection-lost) | `Reconnecting call…` |
| Ended | both | Centered disposition on stage | Close optional per timer | Auto-dismiss 2 s/1.5 s or Close; focus returns | `No answer`, `Call declined`, `{Name} ended the call.`, `Call ended — connection lost.`, `Unavailable` + helper |

### 4.3 MessageComposer states

| State | Field | Send | Helper/above | Notes |
|---|---|---|---|---|
| Empty, online | Placeholder `Write a message…` | Disabled | None | Enter does nothing |
| Typing | Auto-grow to cap | Enabled | Counter at ≥1,800 | Typing signal throttled |
| At limit | Blocks further input | Enabled | `2,000 / 2,000`; helper `Messages can be up to 2,000 characters.` | Pasted overflow trimmed |
| Sending | Cleared, keeps focus | Disabled until text | None | Row shows `Sending…` |
| Offline | Disabled/read-only | Disabled | `You're offline. Reconnect to send messages.` | Draft retained |
| Channel read-only | Replaced by notice | Not shown | `You don't have permission to send messages in this channel.` | Defensive |
| Rate limited | Value retained, editable | Disabled with countdown | Alert `You're sending messages too quickly. Try again in {seconds} seconds.` | Clears when timer ends |
| Draft restored on channel switch | Previous in-memory value | Per validity | None | Not persisted across restarts |

### 4.4 ConnectionBanner states

| State | Visual | Copy | Action | Live region |
|---|---|---|---|---|
| Online | Not rendered | — | — | Toast `Back online.` |
| Offline | Warning strip: surface-low, hairline, warning icon + text | `You're offline — messages will be available when you reconnect.` | `Retry` (if handler) | `role="status"` polite |
| Reconnecting | Same strip + neutral progress | `Reconnecting…` | None | `role="status"` polite |
| Offline launch, no cache | Full-screen ErrorState neutral | `You're offline` / `Messages will be available when you reconnect.` | `Retry` | `role="alert"` or labelled region |

### 4.5 Presence display matrix

| Status | Dot/glyph shape | Text | Token (dark/light) |
|---|---|---|---|
| Online | Filled success dot; avatar dot solid with 2 px cutout ring | `Online` | `--color-presence-online` |
| Offline | Hollow ring; slash while local offline | `Offline` / `Offline · Last seen …` / `Presence unavailable while offline` | `--color-presence-offline` |
| In voice | Amber Mic/Volume2 glyph (and optional 8 px dot where a compact indicator is needed) | `In voice` / `In lounge` context detail | `--color-presence-voice` |
| In a call | Phone glyph in teal | `In a call` | `--color-presence-call` |

Mute/deafen never changes presence text. Every presence includes accessible text label.

### 4.6 ChannelRow combinations

| Selected | Unread | Voice | Visual |
|---|---|---|---|
| No | false | text | Default `on-surface-variant` body; hover surface-high |
| No | true | text | `on-surface` + trailing 8 px carmine dot (`aria-label="Unread"`) or count pill; accessible unread count |
| Yes | false/true | text | `surface-highest` + 6 px carmine dot + `label` weight + `aria-current="page"`; unread dot may remain |
| No | n/a | voice count 0 | Voice glyph + name `on-surface-variant` |
| No | n/a | voice count n | Voice glyph + name + trailing mono count; accessible `n people connected` |
| Yes | n/a | voice | Selected row styling; self connected adds status text/dot in voice stage/On Air card |
| Any | any | any | Offline cached rows remain selectable; joining/voice actions disabled with offline copy |

---

## 5. Accessibility & acceptance checklist

1. Every control has a visible label or accessible name; every icon-only button has `aria-label` and (desktop) a tooltip; disabled-as-unavailable controls stay focusable with `aria-disabled` + reason.
2. Focus-visible ring (`--focus-ring` 2 px, offset 2 px) visible on all interactive elements in both themes; overlays trap focus and restore it; Esc/Back rules per UX_SPEC §7.2.
3. Inputs have visible labels, `aria-describedby` helpers/errors, `aria-invalid`; errors include icon + text; no placeholder-only labels; Android input font ≥16 px.
4. Contrast: text ≥4.5:1, UI boundaries/focus/presence ≥3:1 in both themes using `DESIGN_TOKENS.md` §2.3; `--color-accent` for brand text/icons; `--color-border-control` for control boundaries; status text grades for success/warning.
5. Presence/speaking/mute/unread/errors/destructive actions never rely on colour alone; role/status pills include text (+ icon where meaningful); no role-coloured usernames.
6. Touch targets ≥44×44 px Android with 8 px spacing; primary mobile buttons 48 px; safe-area insets applied to bars, drawers, sheets, composer and call stage.
7. Motion honours `prefers-reduced-motion`: no transforms/slides/pulses/shimmer; speaking rings static; spinners static/non-flashing; durations ≤ `--motion-reduce-duration`.
8. Overlays: dialogs/sheets/call overlay use `role="dialog" aria-modal="true"` + labelledby/describedby, scrim, focus trap; call overlay ignores Esc/Back for incoming/active/reconnecting; scrim click never ends calls.
9. Text zoom 200% / 320 px width reflows without horizontal scroll; long channel/friend names truncate with accessible full name; body text wraps.
10. Icons are inline Lucide 1.75 stroke with `aria-hidden` when decorative; no emoji/Material Symbols/icon fonts; logo is MeetVMark SVG + Instrument Sans 800 `Vimto` text; no serif face, no droplet/seal/measure/stamp/ledger remnants.
11. Type uses only the semantic roles in `DESIGN_TOKENS.md` §3.2; JetBrains Mono only for metadata; no serif; wordmark accessible name "Vimto", mark decorative when adjacent.
12. Copy uses exported action titles (`Sign In`, `Create Account`, `Send`, `Add Friend`, `Join Lounge`, `Leave`, `End Call`) with full accessible names for compact labels (`Add`, `End`); no decorative numbering or system jargon.
