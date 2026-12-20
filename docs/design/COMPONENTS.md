# Vimto Component Specification

**Status:** Phase 0 design baseline  
**Related:** `docs/design/UX_SPEC.md` (flows and copy), `docs/design/DESIGN_TOKENS.md` (values), `docs/design/WIREFRAMES.md` (ASCII layouts).

This document is the implementation contract for the shared React + TypeScript component layer used by both the Windows desktop window and the Android build. Prop names are design-level names; exact TypeScript signatures may be refined during implementation, but semantics, states, keyboard behavior, and accessibility requirements are normative.

Visual values come from the **Cordial Ink** direction in `DESIGN_TOKENS.md`: warm ink/oat-paper neutrals, one deep cordial-red accent, tonal vermilion destructive treatments, restrained 4–12 px radii, and Fraunces reserved for the wordmark and page-level empty-state titles. See `DESIGN_TOKENS.md` §0 for the anti-slop guardrails and §12 for component tokens.

---

## 1. Conventions

- **Visual tokens only.** Components consume semantic or component CSS custom properties from `DESIGN_TOKENS.md`. No raw hex values in component code.
- **One icon set.** Lucide outline icons only, 16/20/24 px with 1.5–1.75 px optical strokes, decorative icons `aria-hidden="true"`, icon-only controls always labelled. No emoji, filled icon packs, or icon fonts.
- **No hover-only or touch-only features.** Desktop hover actions are duplicated by keyboard focus (`focus-within`) and a visible overflow button; Android long-press actions are duplicated by a visible More button.
- **Semantic HTML first.** A button is `<button type="button">` unless it submits a form; links are `<a>`; dialogs use the platform modal pattern described below. Do not attach click handlers to non-interactive elements.
- **Controlled inputs.** Form components accept `value` + `onChange`, display errors passed by the parent, and never swallow validation failures.
- **Props with leading underscore or `is`?** Booleans use positive names (`disabled`, `loading`, `selected`, `pressed`, `open`). Avoid `is` prefixes except where a prop name would collide with a DOM attribute (`isOpen` is fine for overlays).
- **Focus return.** Any overlay or menu returns focus to the control that opened it. If that control no longer exists, focus moves to the content heading or next logical container (never `body`).
- **Loading preserves layout and focus.** Use skeletons that occupy the final row/card footprint; never unmount a focused control merely to show a spinner inside it.
- **Reduced motion.** All transforms/pulses described here are disabled or replaced with instant/opacity-only changes under `prefers-reduced-motion: reduce`.

---

## 2. Component inventory

### 2.1 Button

**Purpose:** labelled action trigger for forms, dialogs, call controls, and primary flows.

**Anatomy:** optional leading icon (16/20 px) + label + optional trailing icon, optional inline spinner.

**Props / variants**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `variant` | `"primary" \| "secondary" \| "ghost" \| "danger" \| "danger-outline"` | `"primary"` | Primary = Cordial solid (the only filled red-family action); secondary = surface-2 with border; ghost = transparent; **danger-outline = default destructive entry** (tonal vermilion: `--color-danger-bg-subtle` bg, `--color-danger-fg` text/icon, `--color-danger-border` border) for Decline, Rotate code entry, Delete community entry, Kick entry, Disconnect; **danger = solid vermilion reserved for final destructive commitment** (Delete/Kick/Rotate confirm, Sign out confirm, End call while active). Destructive buttons always include a destructive icon (Trash2, PhoneOff, UserMinus, RotateCw, LogOut) plus an explicit verb. |
| `size` | `"sm" \| "md" \| "lg"` | `"md"` | 32 / 40 / 48 px heights. Use `lg` for auth submits and Android full-width CTAs; controls inside cramped panes use `sm` only on desktop. |
| `loading` | `boolean` | `false` | Shows spinner, sets `aria-busy="true"`, disables activation, keeps `loadingLabel` visible. |
| `loadingLabel` | `string` | — | E.g., "Signing in…", "Creating account…", "Joining…". When loading, this replaces the label text (width should be reserved to avoid layout jump). |
| `disabled` | `boolean` | `false` | Uses disabled tokens; `disabled` attribute; excluded from tab order. If disabled for offline state, a visible helper nearby explains why (tooltips on disabled buttons are unreliable). |
| `fullWidth` | `boolean` | `false` | Mobile CTAs and stacked dialog footers. |
| `iconLeft` / `iconRight` | `LucideIcon` | — | 16 px for `sm`, 20 px for `md`/`lg`. |
| `type` | `"button" \| "submit"` | `"button"` | Forms pass `"submit"`. |
| `onClick` | `() => void` | — | — |

**States:** default, hover, active/pressed, focus-visible (2 px outline, 2 px offset), loading (aria-busy, activation blocked, focus retained on the button), disabled, full-width. No selected/toggle state — use `IconButton` with `aria-pressed` or `Toggle` semantics for toggles.

**Accessibility & behavior**

- Accessible name is the visible label. If an icon adds meaning, it is decorative; the label carries the verb.
- Minimum height on touch is 44 px: use `size="lg"` (48 px) or apply the touch-target token to `md` when `(pointer: coarse)`.
- Never put interactive content inside a Button. Destructive entry points use `danger-outline` (tonal vermilion + destructive icon + explicit verb) and never Cordial brand fill. Opening a destructive action shows a confirmation dialog; the final confirmation button (and End call while a call is active) is the only place a `danger` solid vermilion button appears, with Cancel as `secondary` and initial focus on Cancel. Error text and validation never use Cordial tokens.
- Loading state keeps focus and does not collapse width noticeably. Do not use `aria-live` on the spinner itself; the form or live region communicates completion/errors.

---

### 2.2 IconButton

**Purpose:** compact icon-only action (toolbar actions, mic/camera/deafen, message overflow, close buttons, copy).

**Anatomy:** square hit target with centered 20 px icon (16 px for `sm`).

**Props / variants**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `label` | `string` | **required** | Accessible name (also default tooltip text on hover-capable desktop). |
| `icon` | `LucideIcon` | **required** | Decorative; `aria-hidden`. |
| `variant` | `"ghost" \| "solid" \| "danger-ghost" \| "on-overlay"` | `"ghost"` | Ghost = transparent + hover wash; solid = surface-2; danger-ghost = vermilion icon on hover `danger-bg-subtle` (used for Disconnect on the mobile mini-bar); on-overlay = opaque neutral stage control (`--call-control-bg` + stage border) for call/video overlay controls, circular only in that context. |
| `size` | `"sm" \| "md" \| "lg"` | `"md"` | 32 / 36 (44 touch) / 44 px. Touch targets are always ≥ 44×44 px regardless of visual icon size. |
| `pressed` | `boolean` | — | When defined, renders `aria-pressed` and uses pressed styling (e.g., mute/camera toggles). |
| `tooltip` | `string \| false` | `label` | Desktop hover/focus tooltip; `false` disables (still requires `label`). |
| `disabled` | `boolean` | `false` | Use sparingly; visible helper or `aria-describedby` explains why (e.g., "Undeafen to change your microphone"). |
| `badge` | `ReactNode` | — | Optional small count/indicator; excluded from accessible name unless parent describes it. |
| `onClick` | `() => void` | — | — |

**States:** default, hover, pressed (`aria-pressed="true"`), active, focus-visible, disabled. When `pressed` toggles, the icon swaps (e.g., `Mic` ↔ `MicOff`, `Video` ↔ `VideoOff`, `Copy` ↔ `Check` transient) and `aria-pressed` changes; state is not conveyed by background color alone.

**Accessibility & behavior**

- `label` must describe the action or state unambiguously. For toggles, keep the action name stable and expose state: label "Mute microphone" with `aria-pressed="true"` when muted, plus visible status "You are muted". For copy buttons, transiently change the label/live region to "Copied" instead of leaving an ambiguous pressed state.
- Tooltips are shown only on hover-capable/fine-pointer devices; Android relies on the accessible name and, where space allows, visible labels. Tooltips are not the only carrier of essential information.
- Do not nest inside another button/link.

---

### 2.3 TextField

**Purpose:** labelled single-line input for auth, invite codes, join code, add friend, profile edit, settings filters.

**Anatomy:** visible label (with optional required indicator) → input container (leading icon optional, input, trailing action optional) → helper text or error row (error icon + text).

**Props / variants**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `label` | `string` | **required** | Always visible. Placeholder is supplementary, never a label replacement. |
| `value` / `onChange` | `string` / `(v: string) => void` | — | Controlled. |
| `type` | `"text" \| "password" \| "search"` | `"text"` | Password variant renders the show/hide `IconButton` inside the field. |
| `variant` | `"default" \| "code"` | `"default"` | `code` uses `mono-md`, uppercase display, `autocapitalize="characters"`, `autocorrect="off"`, `spellcheck="false"`. |
| `placeholder` | `string` | — | Use only for examples ("username", "e.g. VIMT-7K2Q-9XPD"); hide from accessible name (label already names the field). |
| `helperText` | `string` | — | `caption` muted; hidden while `error` is present (error replaces helper). |
| `error` | `string` | — | Renders error icon + message in danger fg, sets `aria-invalid="true"`, `aria-describedby` points to the error id. |
| `required` | `boolean` | `false` | Adds `aria-required="true"` and a visible "(required)" hint in the label line or helper. |
| `disabled` / `readOnly` | `boolean` | `false` | Disabled uses disabled surface/text; readOnly keeps normal contrast and is focusable/copyable (used for usernames and invite codes). |
| `leadingIcon` | `LucideIcon` | — | Decorative 16/20 px; does not replace label. |
| `trailingAction` | `{ label, icon, onClick, pressed? }` | — | E.g., password reveal, clear search. Rendered as a labelled `IconButton` (36/44 px hit area). |
| `maxLength` | `number` | — | Show counter when `showCounter` is true (e.g., 140/160). |
| `autoComplete`, `inputMode`, `autoCapitalize`, `spellCheck`, `enterKeyHint` | native-ish | — | Auth fields set appropriate autocomplete: `username`, `current-password`, `new-password`; code fields disable autocorrect/spellcheck. |
| `onBlur` / `onKeyDown` | handlers | — | Parent performs validation on blur and Enter submits form. |

**States:** default, hover (border strengthens), focus-visible (outline + border focus), filled, reading placeholder, error, disabled, readOnly, password-revealed. On Android the single-line height is 48 px and font is 16 px (`body-lg`); desktop is 40 px with `body-md` (password/code follow the same sizing).

**Accessibility & behavior**

- Use `useId()` to link `label[for]`, `aria-describedby` (helper or error), and `aria-invalid`. Errors are announced when focus moves to the field on form submit, and form-level alerts use `role="alert"`.
- Password reveal button has `aria-label="Show password"` / `"Hide password"` and `aria-pressed`; after toggling, focus remains on the reveal button and the caret/selection stays usable.
- Do not rely on red border only: error includes icon + text + `aria-invalid`.
- Input fields inside modals/sheets remain keyboard-aware (see BottomSheet).
- `autoFocus` only in desktop dialogs where the input is the primary task (Join community); never auto-focus on Android in a way that hides context behind the soft keyboard without scrolling into view.

---

### 2.4 Textarea and MessageComposer

**Purpose:** `Textarea` is a generic multi-line input (bio, descriptions); `MessageComposer` is the dedicated message-entry bar for text channels.

**Textarea props:** `label`, `value`, `onChange`, `rows` (default 3), `maxLength`, `showCounter` (default `true` when `maxLength` is set), `helperText`, `error`, `disabled`, `placeholder`, `autoGrow` (max 6 lines). States mirror TextField.

**MessageComposer anatomy:** container (`--composer-bg`, radius `--radius-lg` 8 px) → auto-growing text field (`--composer-field-bg`, radius `--radius-md` 6 px, `body-lg` 16 px) with placeholder "Message #{channel}" → trailing **Send** button (`radius-md` 6 px, not a floating circle; SendHorizontal 20 px icon, accessible label "Send message"; Cordial solid when active, neutral disabled surface when empty/offline). No attachment button in v1. A helper/status row sits above the composer inside its container for offline/error/counter states.

**Props / variants**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `channelName` | `string` | **required** | Used in placeholder and form label. |
| `value` / `onChange` | `string` / `(v: string) => void` | — | Parent owns the draft per channel. |
| `onSend` | `() => void` | **required** | Called on Enter (desktop semantics) or Send activation when valid. Parent clears draft on accepted send. |
| `onTyping` | `() => void` | — | Optional throttled typing signal (≤ 1 per 3 s) when value changes. |
| `disabled` | `boolean` | `false` | Replaces field + Send with read-only reason text when channel is read-only. |
| `offline` | `boolean` | `false` | Keeps textarea visible but read-only/disabled, Send disabled, helper "You're offline. Reconnect to send messages." |
| `maxLength` | `number` | `2000` | Counter appears at ≥ 90% of limit ("1,800 / 2,000"), `aria-describedby` links counter. Paste overflow is trimmed to limit with helper "Messages can be up to 2,000 characters." |
| `error` | `string` | — | Non-offline failure (e.g., rate-limited alert appears above; composer retains draft). |
| `autoFocus` | `boolean` | `false` | After selecting a channel on desktop, focus composer only if the previous focus was in the previous composer; otherwise focus content heading. On mobile, never auto-open the keyboard on screen push. |

**Behavior**

- **Desktop (`(hover: hover) and (pointer: fine)` or hardware keyboard):** Enter sends, Shift+Enter inserts newline. If `event.nativeEvent.isComposing` (IME composition) is true, Enter does not send. Enter on an empty/whitespace value does nothing. Send button disabled when trimmed value is empty, offline, or disabled.
- **Android touch:** Enter inserts newline; the visible Send button sends. Send button is at least 44×44 px and sits at the trailing edge of the composer, vertically aligned to the first line when the field is short and to the bottom when expanded.
- Auto-grow until `--layout-composer-max-h` (desktop 6 lines, mobile 4 lines), then internal scroll. Keep the caret visible; preserve selection when value is replaced by parent.
- During slow/failed sends, the composer remains usable for new messages; failures render as message bubbles ("Not sent" with Retry/Remove).
- Input is plain text; newlines preserved; HTML is never rendered.

**Accessibility**

- `<form aria-label="Message #{channel}">`; textarea has visible-to-screen-reader label ("Message #{channel}") and `aria-describedby` pointing to shortcut help (visually hidden on desktop: "Press Enter to send, Shift+Enter for a new line") and counter/offline helper when present.
- After send, focus stays in the textarea. After channel switch, focus strategy above.
- Send button's `disabled` reflects validity; its accessible name is "Send message". It does not rely on icon alone for screen readers.
- Live region announcements of send failures are handled by the parent's toast/live region; the composer does not announce every keystroke.

---

### 2.5 Avatar

**Purpose:** visual identity for users and communities using generated initials + color in v1 (no image upload).

**Anatomy:** circular (users) or squircle (communities) colored surface with centered white initials; optional presence badge/dot at bottom-right; optional ring for speaking call/voice contexts handled by parent.

**Props / variants**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `name` | `string` | **required** | Used for initials and accessible label. |
| `color` | avatar color key | derived | One of the tested avatar fills in `DESIGN_TOKENS.md` §12.3; deterministic fallback from user ID/name hash. |
| `size` | `"xs" \| "sm" \| "md" \| "lg" \| "xl" \| "2xl"` | `"md"` | 20 / 28 / 40 / 48 / 80 / 112 px. |
| `shape` | `"circle" \| "squircle"` | `"circle"` | `squircle` uses `--radius-lg` for communities/rail. |
| `presence` | `"online" \| "offline" \| "in-voice" \| "in-call" \| "unknown" \| null` | `null` | When set, renders a presence badge: dot for online/offline, glyph badge for in-voice/in-call. |
| `decorative` | `boolean` | `false` | True when adjacent visible text already names the user; sets `aria-hidden` and no role/label. |
| `labelSuffix` | `string` | — | Optional extra accessible context, e.g., "You" or role. |

**States:** with/without presence, each presence value, speaking (parent adds a ring class on the wrapper, not part of Avatar), loading (not applicable — generated locally), missing name fallback "?".

**Accessibility**

- Initials: first letter of first two whitespace-separated words; for single names, first two characters; emoji-only names use the first grapheme; clamp visible initials to 2.
- Standalone avatar: `role="img"`, `aria-label="{name}, {presence label}"`; decorative avatars are `aria-hidden="true"`. If an avatar is inside a button (friend row, profile trigger), the button carries the name and presence; the avatar itself is decorative to avoid duplicate announcements.
- Presence badge shape differs by state (filled dot / hollow dot / speaker glyph / phone glyph) and is never color-only; the parent component also renders the text label via `PresenceIndicator` where space allows. Tooltip/long-press on the avatar may show "Name — In voice" on desktop; accessible name always includes the text.
- Approved fills are the eight tested identity fills in `DESIGN_TOKENS.md` §12.3 (Cordial, Ruby, Brick, Honey, Pine, Teal, Olive, Ink), all with white initials at ≥ 6.3:1. They are identity colors only and never signal presence or error; the profile picker labels each swatch by name, shows a check + ring when selected, and never relies on color alone.

---

### 2.6 PresenceIndicator

**Purpose:** text + icon representation of a user's presence. Used in member rows, friends list, profiles, user panel, and typing contexts where presence labels are displayed.

**Anatomy:** inline status icon (16 px) + label text; optional secondary last-seen text.

**Props / variants**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `status` | `"online" \| "offline" \| "in-voice" \| "in-call" \| "unknown"` | **required** | "unknown" is used only while the local client is offline and presence data is stale. |
| `lastSeen` | `string` (already formatted relative time) or ISO timestamp | — | Rendered as "Offline · Last seen 2h ago" only when status is offline and backend provided it. Never fabricate. |
| `showLabel` | `boolean` | `true` | False only when a parent accessible label already carries the full presence text (e.g., compact avatar row); the icon still needs a visually hidden label. |
| `size` | `"sm" \| "md"` | `"md"` | `sm` for tight metadata/caption; `md` for member/friend rows. |
| `channelName` | `string` | — | Optional detail rendered separately (e.g., on a member's profile as "In voice · Lounge" if the API provides channel visibility); PresenceIndicator label itself remains "In voice". |

**Labels:** "Online", "Offline" (+ "· Last seen {relative}"), "In voice", "In a call", "Presence unavailable while offline" (for unknown, rendered with the hollow offline icon and muted style).

**States & accessibility**

- Color + icon/shape + text always together. The status icon uses `aria-hidden="true"` and the visible label is the accessible text; no extra `role="status"` per row (avoid announcement storms when many presences update). Parent lists may announce high-level changes when relevant.
- For `unknown`, the icon is a hollow dot with a diagonal slash and the label reads "Presence unavailable while offline"; do not show stale green dots or "Online" while the local client is offline.
- Last seen formatting is coarse and human ("just now", "5m ago", "2h ago", "Yesterday"); exact timestamp is available as `title`/accessible description on desktop. If backend omits last seen, show only "Offline".
- Mute/deafen never map to a PresenceIndicator status.

---

### 2.7 Badge

**Purpose:** compact non-interactive label for counts, roles, statuses, and "coming later" markers.

**Props / variants**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `variant` | `"neutral" \| "brand" \| "success" \| "warning" \| "danger" \| "outline"` | `"neutral"` | Counts/mentions use `danger` or `neutral`; "You" uses `brand`; "Coming later" uses `outline`/`neutral`; role badges: Owner = `brand` + lock/crown icon, Admin = `neutral` + shield icon, Member = `neutral`. |
| `size` | `"sm" \| "md"` | `"sm"` | 18 px height for role/status tags; 24 px for tab/count badges. |
| `shape` | `"pill" \| "tag"` | `"pill"` for counts, `"tag"` for roles/statuses | Tag uses `--radius-sm`. |
| `icon` | `LucideIcon` | — | Decorative unless it carries unique meaning (e.g., lock on Owner, clock on "Coming later"); include that meaning in the label text. |
| `children` | `string` | **required** | E.g., "Owner", "Admin", "Member", "Soon", "3". |

**Count helper:** `formatCount(n, max=99)` returns "99+" above max. The badge itself only displays the string; parent supplies the accessible context ("3 unread messages", "Pending, 2").

**Accessibility**

- Badges are text, not buttons. Color is never the only signal: role text, icon, and label are present.
- Screen readers should hear the badge in context via the parent's accessible name where the badge is nested inside a button (e.g., "Friends, 2 pending requests"). Standalone badges are read as plain text.
- Do not use `aria-live` on count badges directly; the parent list/tab may announce summary changes.

---

### 2.8 Tooltip

**Purpose:** desktop hover/focus hint for icon-only controls, truncated names, and shortcuts. Supplementary only.

**Props / API:** `<Tooltip content={ReactNode} placement="top" | "bottom" | "left" | "right" delay={400}>trigger</Tooltip>`; optional `disabled`, `shortcut` (e.g., "Ctrl+Shift+M" rendered as kbd hint).

**Behavior**

- Enabled only on hover-capable fine pointers (`(hover: hover) and (pointer: fine)`); on Android touch it is not shown (long-press is reserved for message actions/context).
- Opens after ~400 ms hover on pointer enter; opens immediately on keyboard focus-visible if the trigger's visible label is absent or truncated; stays open while hovered/focused; closes on pointer leave, blur, Esc, scroll of an ancestor, or pointer down. Esc closes the tooltip without moving focus or closing the parent overlay.
- Placement with collision detection (flip/shift within viewport); portaled to root at `--z-tooltip`; no interactive content inside; never wraps a disabled element directly (wrap in a focusable span or provide visible helper).
- Tooltip content is brief (≤ 60 characters preferred); for shortcuts, show "Mute (Ctrl+Shift+M)" style. The trigger keeps its own accessible name; the tooltip is linked via `aria-describedby` when it adds information, and does not duplicate an existing identical label in a way that causes double announcements.

**Accessibility:** `role="tooltip"`, not focusable, closes on Esc; content must be readable by screen readers through `aria-describedby`. Never the only place where essential instructions (device settings steps, permission reasons, offline reasons) appear.

---

### 2.9 Modal / Dialog

**Purpose:** centered, blocking overlay for auth-adjacent actions like Join community, Settings, Community settings, user profile, confirmations, and delete/rotate/kick confirmations on desktop. Android uses full-screen pushes or BottomSheet for most of these, but confirmation dialogs may use Modal pattern if needed.

**Anatomy:** scrim (`--color-bg-overlay`) → centered panel (`--modal-bg`, border, radius, shadow) → header (title, optional description, optional Close `IconButton`) → scrollable body → footer (actions, right-aligned on desktop).

**Props / variants**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `open` / `onClose` | `boolean` / `() => void` | — | Controlled. |
| `title` | `string` | **required** | `aria-labelledby` target; rendered as `heading-lg` or `heading-md` (use `heading-xl` for top-level settings). |
| `description` | `string` | — | `aria-describedby` target; keep concise. |
| `size` | `"sm" \| "md" \| "lg" \| "xl"` | `"md"` | 400 / 420 / 720 (Settings) / 760 (Community settings) px max-width; all capped by `100vw − 2 × --layout-modal-gutter` and max-height `85vh`. |
| `variant` | `"standard" \| "confirm" \| "destructive"` | `"standard"` | Confirms/destructive use a compact panel, no header close icon needed (Cancel is always present). |
| `dismissible` | `boolean` | `true` for standard, `false` for destructive/keyboard-critical in-progress | When true, Esc and scrim click close. During in-flight destructive actions (rotate/delete/kick), set false and show loading; otherwise allow Cancel unless request is in flight. |
| `closeOnScrim` | `boolean` | `variant === "standard"` | Destructive confirms never close on scrim click to avoid accidental dismissal ambiguity; Esc still cancels when not in flight. |
| `dirty` | `boolean` | `false` | If dirty and user tries to close (Esc/scrim/Close), show an inline confirm ("Discard unsaved changes?" / **Keep editing** / **Discard**) instead of silently closing. |
| `initialFocusRef` | ref | — | Default: `[data-autofocus]` element; for destructive confirmations default is Cancel. |
| `footer` | `ReactNode` | — | Or declarative `actions` array; mobile footers stack full-width with primary on top or bottom per platform convention (see COMPONENTS layout notes). |
| `children` | `ReactNode` | — | Body; scrolls with `overflow-y: auto` if it exceeds max-height. |

**Behavior & states**

- Opening: render portal, apply scrim, set background inert (`inert` or `aria-hidden` on app root) and lock body scroll, focus initial target, trap Tab/Shift+Tab inside the dialog. Nested dialogs are avoided; if one opens, only the topmost responds to Esc and traps focus.
- Closing: restore focus to the opener (or fallback). Esc closes when dismissible and no request is in flight. Close icon has accessible label "Close".
- Loading/error states inside dialogs keep the dialog open; destructive buttons show loading labels and disable Cancel while the request is in flight (or allow safe abort only if backend supports it; default disable to avoid ambiguous outcomes).
- Content can be long: body scrolls; header and footer stay pinned; on viewports shorter than the dialog, max-height keeps actions reachable. On Android, modal-style dialogs (if used) never exceed `100dvh` and respect safe-area insets.

**Accessibility**

- Root: `role="dialog" aria-modal="true" aria-labelledby={titleId} aria-describedby={descriptionId?}`. Focus trap includes the dialog container and all tabbable descendants. Initial focus rules in UX_SPEC §7.2. Return focus on close. `aria-busy` on the dialog when a primary request is pending.
- Scrim click closes only when dismissible; Esc is always equivalent to Cancel for confirmations (unless request in flight). Incoming/active calls are **not** implemented with this component (see CallOverlay; Esc/Back ignored there).
- Use a real heading element inside for document outline (`h2`), title text matches the open control's context.

---

### 2.10 BottomSheet (Android)

**Purpose:** touch-friendly panel sliding from the bottom for the expanded voice controls, community switcher, long-press message actions, profile/action menus, and short forms/confirmations on Android.

**Anatomy:** scrim → sheet panel with top rounded corners (`--sheet-radius`), drag handle (decorative), header (title + optional Close `IconButton`), optional description, scrollable body, optional sticky footer, bottom safe-area padding.

**Props**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `open` / `onClose` | `boolean` / `() => void` | — | Controlled. |
| `title` | `string` | **required** | `aria-labelledby`; header shows it; optional description via `aria-describedby`. |
| `dismissible` | `boolean` | `true` | Scrim tap, swipe-down, Back, Esc close when true. If a request is in flight, prevent dismissal until settled or show loading footer. |
| `maxHeight` | CSS length | `80dvh` | Voice sheet/action sheets auto-size to content up to max; scroll body when exceeded. |
| `footer` | `ReactNode` | — | Sticky above bottom safe area; primary actions `lg` full-width 48 px. |
| `initialFocus` | `"first" \| "title" \| ref` | per content | Action sheets focus the title container (tabindex −1) so the first swipe/swipe gesture isn't misread as activation; forms focus first field only if it won't be obscured by the keyboard. |
| `dragHandle` | `boolean` | `true` | Purely visual affordance; not the only way to close (Close/Back/scrim always available). |

**Gestures & behavior**

- Enter: slide up 180 ms `--easing-decelerate` + scrim fade; exit: slide down 140 ms `--easing-accelerate`. Reduced motion: opacity change ≤ 100 ms, no transform.
- Swipe down on the header/handle (or sheet body when not scrolled) with threshold ~25% of sheet height or high downward velocity closes. Scrolling content inside the body must not accidentally dismiss when the gesture starts on scrollable content unless at scroll top and clearly dragging the handle/header.
- Keyboard-aware: when a sheet contains an input, use the visible viewport (`visualViewport` / `100dvh`) and translate the sheet above the keyboard; body remains scrollable so fields/actions are reachable.
- Back: closes the sheet (same as `onClose`). Focus trap and return focus as Modal. `role="dialog" aria-modal="true"`. Background inert. Only one sheet at a time.

**Accessibility**

- Drag handle is `aria-hidden`; close is available via Close button, scrim, Back, and Esc (hardware keyboard). Initial focus and focus return match Modal rules. Content order: title/close → body → footer. Body scroll area has `overscroll-behavior: contain`. Do not use BottomSheet for the incoming call ring (use CallOverlay).

---

### 2.11 Toast

**Purpose:** brief, non-blocking confirmation of actions or errors that do not require a decision (e.g., "Back online.", "Invite code rotated…", "Disconnected from Lounge.").

**Props / API:** imperative `toast({ tone: "info" | "success" | "error", message, duration?, action?: {label, onClick} })` through a single `ToastProvider`; or declarative `<ToastRegion toasts onDismiss>`. Limit 3 visible; queue the rest.

**Anatomy:** small elevated surface (`--toast-bg`, radius lg, shadow-2) with tone icon (info/success/error) + message + optional action button + optional dismiss IconButton for errors/actions.

**Behavior & states**

- Enter 140 ms fade/slide 4 px; auto-dismiss default 3,000 ms (2,000 ms for call dispositions, 5,000 ms for errors with actions); pause timer while hovered/focused/hovered-within; resume on leave/blur. Dismiss on Esc only when focus is within the toast/region; do not steal focus when appearing.
- Desktop position: fixed bottom-right, 16 px from edges, stacked upward above the voice bar when visible. Android: fixed top-center below the safe area + 8 px, width `min(100% − 32px, 420px)`; avoids the bottom controls and mini-bar. On call overlay, toasts still appear at the top-center on both platforms so call buttons at the bottom are never covered. Respect safe-area insets on both platforms.
- `role="status"` / `aria-live="polite"` for info/success; `role="alert"` for error. Toasts are not the sole carrier of critical, persistent errors: inline errors/ErrorState remain in the surface that failed.

**Accessibility:** message text is complete without relying on the icon or color; action button meets touch target (≥ 44 px Android); dismiss button has label "Dismiss notification". Announce via live region once; repeated identical toasts within 2 s coalesce. Do not move focus to a toast.

---

### 2.12 Tabs

**Purpose:** switch between peer views inside a screen: Friends sections (All / Online / Pending / Blocked), Settings sections, Community settings (Invites / Members / Channels), auth mode switch (Login ↔ Register link uses navigation, not Tabs).

**Props / variants**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `tabs` | `Array<{ id, label, count?, icon?, disabled? }>` | **required** | `count` renders a Badge; accessible label combines e.g., "Pending, 2". |
| `value` / `onChange` | `string` / `(id) => void` | — | Controlled. |
| `variant` | `"underline" \| "vertical" \| "segmented"` | `"underline"` | `underline` for content headers/mobile tab rows; `vertical` for desktop settings navigation; `segmented` for compact mobile filters (e.g., Text/Voice channel type selection is a radio group, not Tabs). |
| `orientation` | `"horizontal" \| "vertical"` | derived from variant | Vertical supports Up/Down arrows. |
| `ariaLabel` | `string` | **required** | E.g., "Friends sections", "Settings sections". |
| `stretch` | `boolean` | `false` | Horizontal tabs may scroll horizontally on narrow mobile widths; active tab scrolls into view, with edge fade cues. Avoid squeezing labels below readable width. |

**Behavior & states:** selected, hover, focus-visible, pressed. Keyboard: roving tabindex (only selected tab in tab order); Left/Right (or Up/Down for vertical) moves and activates on focus (automatic activation, since panels are local and cheap); Home/End jump to first/last. Tab key moves into the active panel. Panels are labelled by their tab (`aria-labelledby`) and can receive focus if they contain no focusable elements. Selection uses underline/weight + `aria-selected`, never color alone. Touch targets ≥ 44 px on Android (add vertical padding).

**Accessibility:** `role="tablist"`, each `role="tab"` with `aria-selected`, `aria-controls`, `id`; panel `role="tabpanel"` with `aria-labelledby`, `tabIndex={0}` when needed. Counts are included in the tab's accessible name. Disabled tabs (rare) use `aria-disabled` and remain focusable to explain why, or are omitted entirely if permanently unavailable.

---

### 2.13 DropdownMenu

**Purpose:** compact action menu for community header, channel rows, member rows, friend rows, message actions, and auth/user panel. Android renders the same items as an action BottomSheet.

**Props**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `trigger` | `ReactNode` (usually `IconButton` with `aria-haspopup="menu"`) | **required** | The trigger owns `aria-expanded` and `aria-controls`; the component composes these via render prop or clone. |
| `items` | `MenuItem[]` | **required** | `{ id, label, icon?, tone?: "default" \| "danger", disabled?, description?, checked?, onSelect, separatorBefore? }`. |
| `open` / `onOpenChange` | controlled | — | Parent may control for analytics/interaction with dialogs. |
| `placement` | `"bottom-start" \| "bottom-end" \| "top-start" \| "top-end"` | `"bottom-end"` for overflow triggers, `"bottom-start"` for header menu | Auto-flips to fit viewport with 8 px margin. |
| `ariaLabel` | `string` | from trigger label | E.g., "Message actions", "Channel actions". |
| `asActionSheet` | `boolean` | auto true on coarse-pointer mobile | On Android, opens a BottomSheet listing items as 48 px rows. |

**Behavior & states:** closed, open (entering 140 ms fade, reduced motion instant), item hover/focus, disabled item (`aria-disabled="true"`, focusable, announced description), destructive item (vermilion tonal text + destructive icon, placed last after a separator; never Cordial brand color). Trigger states: hover, pressed/open, expanded. Keyboard (desktop): Enter/Space/ArrowDown opens and focuses the first enabled item (ArrowUp focuses the last); Up/Down cycle items (disabled items remain focusable so their reason is announced); Home/End jump; Enter/Space activates enabled items; Esc closes and returns focus to trigger; Tab closes the menu and moves focus to the next element; optional typeahead. Pointer click outside closes without stealing focus. Only one menu open at a time. Portaled at `--z-menu`.

**Accessibility:** `role="menu"` with `aria-labelledby`/`aria-label`; items `role="menuitem"` (or `menuitemcheckbox` for checked state); separators `role="separator"`; icons `aria-hidden`. Item labels are complete verbs/objects ("Delete message", "Make admin"). On Android the action sheet renders rows as full-width 48 px buttons; destructive items are separated at the bottom with a vermilion destructive icon and explicit verb; sheet title matches the trigger context ("Message actions", "Channel actions").

---

### 2.14 CommunityRailItem

**Purpose:** one community shortcut in the desktop community rail.

**Props**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `name` | `string` | **required** | Accessible name and tooltip; initials fallback. |
| `color` | avatar color | derived | Used for squircle fill with white initials. |
| `selected` | `boolean` | `false` | `aria-current="page"` (or `true`); brand left indicator + brand-subtle background + primary text. |
| `hasUnread` | `boolean` | `false` | Shows a small unread dot at top-right with ring; pushes accessible name "…unread messages". Does not show counts on rail (low-noise; counts live in channel list). |
| `hasPendingRequests`? | not applicable | — | Friend requests belong to the Friends rail item, not community items. |
| `onSelect` | `() => void` | **required** | — |

**Anatomy & states:** 48×48 px squircle button (`radius-lg` 8 px; within 72 px rail; 44×48 px hit target), centered white initials on a tested identity fill or the Cordial mark for the active state, indicator bar at the rail's left edge (4×28 px selected, 4×14 px hover, 6 px unread dot when not selected; bar is a pseudo-element, not a border), unread dot top-right. Selected background is `--color-bg-selected` (deep wine-brown in dark, pale Cordial tint in light) with primary text and the brand indicator. States: default, hover (`surface-3` + tooltip name), selected, focus-visible, unread, joining/loading (spinner overlay after join; skeleton in list while communities load). Roving tabindex is managed by the parent `CommunityRail`: Up/Down moves, Home/End jumps, Enter/Space selects; the rail is one tab stop.

**Accessibility:** `<button>` with `aria-label="{name}"` plus unread state ("{name}, unread messages") and `aria-current` when selected. Tooltip on hover/focus shows the community name (desktop). Focus ring inside the rail must not be clipped (2 px offset 2 px, pad rail items by 8 px). 64 px compact rail keeps hit target ≥ 44 px. The active/unread indicator is redundant with accessible text.

---

### 2.15 ChannelListItem

**Purpose:** channel row in the sidebar (desktop/compact) and in the Android Communities tab.

**Props**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `type` | `"text" \| "voice"` | **required** | Leading icon: `Hash` or `Volume2` (20 px). |
| `name` | `string` | **required** | Displayed text, truncates; accessible name includes channel type. |
| `selected` | `boolean` | `false` | Selected channel in current community; `aria-current="page"`. |
| `unreadCount` | `number` | `0` | Text channels only; displays a compact count badge (cap "99+") when > 0. |
| `hasUnread` | `boolean` | `false` | Text channels with unread but count not shown/available: bold name + neutral dot. `unreadCount > 0` implies unread styling. |
| `voiceParticipants` | `Array<{id, name, color}>` | `[]` | Voice channels: number = `voiceParticipants.length`. |
| `selfConnected` | `boolean` | `false` | True if local user is connected to this voice channel; adds speaker-accent indicator next to the name + accessible "You are connected". |
| `onSelect` | `() => void` | **required** | Selects/opens channel; never requests mic (joining is a separate CTA). |
| `disabled`? | — | — | Rows remain selectable offline from cache; actions requiring network live elsewhere. |

**Anatomy**

- Text: `#` icon, name, trailing unread count Badge or dot. Unread state = name primary + weight 600 + dot/count; selected = `--color-bg-selected` + left 2 px brand indicator (or icon brand color) + primary name.
- Voice: speaker icon, name; trailing right-aligned participant indicator: up to 2 overlapping 18 px initials avatars + count text (e.g., "2") when occupied, or nothing when empty. On selection, the content view shows full tiles. `selfConnected` shows a small `AudioLines`/brand dot or brand-colored speaker icon + visually hidden/visible secondary "Connected" in the row title tooltip; accessible name includes "You are connected".
- Height 36 px desktop (dense) with 8 px inset and 8 px row side padding; 48 px on Android. Radius 6 px (`--radius-md`); icon-to-label gap 8–12 px. Default channel names use `--color-text-secondary`; unread/selected names use `--color-text-primary` with weight 600. No colored usernames or channel-name text except the brand indicator/icon on the selected row.

**States:** default, hover, focus-visible, selected, unread, unread + selected, voice empty, voice occupied, voice selected, self-connected. Selected + unread keeps count visible. Unread name is not italicized differently for voice; voice channels do not have unread counts. Recent/live updates change participant count without moving the row height.

**Accessibility:** `<button>` with `aria-current` selected. Accessible name examples: "# general, 3 unread messages", "Lounge, voice channel, 2 people connected, You are connected". Icon `aria-hidden`; unread count text includes "unread messages". Parent channel list implements roving tabindex (Up/Down) and group headings (`h2`/`h3` with overline style). Touch targets 48 px; long names truncate with ellipsis, full name in tooltip (desktop) and accessible name.

---

### 2.16 MemberListItem

**Purpose:** member row in the member list, community settings Members tab, and similar user lists (with optional role management actions).

**Props**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `user` | `{ id, displayName, username, avatarColor, initials? }` | **required** | — |
| `role` | `"owner" \| "admin" \| "member"` | **required** | Role Badge shown: Owner (Crown/Lock icon), Admin (Shield icon), Member (neutral, only when `showMemberBadge` in settings). |
| `presence` | `"online" \| "offline" \| "in-voice" \| "in-call" \| "unknown"` | **required** | Passed to Avatar + PresenceIndicator. |
| `lastSeen` | ISO/string | — | Optional. |
| `isSelf` | `boolean` | `false` | Appends "You" badge; "You" is included in accessible name. |
| `showPresenceLine` | `boolean` | `true` | Under the name (or inline): "Online", "In voice", etc. In settings Members tab, presence line may be hidden to reduce noise while editing roles; member list keeps it. |
| `showMemberBadge` | `boolean` | `false` | Settings tab shows "Member" badge for all roles; regular member list hides the Member badge. |
| `onOpenProfile` | `() => void` | — | Clicking the identity area opens the profile overlay. |
| `actions` | menu items array + label | — | Optional overflow `IconButton` with DropdownMenu (e.g., "Make admin", "Move to member", "Kick member"). On Android renders as action sheet. |

**Anatomy:** row (min 48 px, touch 56 px) with Avatar (32–40 px) + presence badge, identity area (name + badges; second line presence or `@username` in settings), optional trailing overflow button. Does not wrap interactive buttons inside a row button: identity area is a button (or row click target) with the overflow button as a sibling.

**States:** online/offline/in-voice/in-call/unknown; self; role owner/admin/member; menu open; action pending (row dimmed? spinner in menu item or disabled); offline stale presence ("Presence unavailable while offline"). In settings, a member being kicked shows loading state on the confirm dialog, and the row is removed after success.

**Accessibility:** Identity button accessible name includes display name, `@username`, role if shown, "(You)" if self, and presence label. Role badge text is read. Overflow label context-specific ("Actions for @username"). Keyboard Enter on identity opens profile; menu key/activation via standard Button/DropdownMenu. Presence icons have text equivalents; color never alone. In member lists, group headings (Owner, Admins, Members / Online, Offline) organize rows.

---

### 2.17 MessageItem

**Purpose:** single message row in a text channel, including grouped, edited, pending, failed, and tombstone states.

**Props**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `message` | `{ id, clientNonce?, author, content, createdAt, editedAt?, deletedAt?, status: "sent" \| "sending" \| "failed" }` | **required** | `deletedAt` takes precedence → tombstone. |
| `isOwn` | `boolean` | `false` | Enables Delete action. |
| `groupedWithPrevious` | `boolean` | `false` | Same author within 7 minutes and no tombstone/date divider between. Hides avatar/name header; shows hover timestamp in the gutter. |
| `highlighted` | `boolean` | `false` | Brief brand-subtle highlight when a user jumps to a message (fades out after ~1.6 s; instant under reduced motion). |
| `canManage`? | — | — | No; message deletion is author-only in v1. |
| `onOpenAuthorProfile` | `() => void` | — | Clicking author name/avatar opens profile overlay. |
| `onCopy` | `(text) => void` | — | Copies plain text; toast/live region "Copied." |
| `onDelete` | `() => void` | — | Opens parent confirmation dialog ("Delete message?"). |
| `onRetry` / `onRemove` | `() => void` | — | Failed-message actions. |
| `onLongPress` / internal | — | — | Mobile long-press opens action sheet; handled by parent/MessageList context. |

**Anatomy & layouts**

- **Ungrouped:** 40 px avatar + author name (600, primary) + timestamp (`caption`, muted; full date on first message of day/hover title) + optional "(edited)" badge text + body (`body-lg`, primary, plain text). On narrow mobile, author name and time wrap within available width; body uses full width after 16 px padding.
- **Grouped:** no avatar/name header; body aligns with previous message body; a muted timestamp appears in the avatar gutter on hover/focus-within (desktop) and is always available in the accessible label.
- **Own messages:** same left-aligned layout; no "You" label required (avatar/name identify).
- **Edited:** " (edited)" in muted caption immediately after content; accessible name/description includes "edited at {time}".
- **Tombstone:** preserves row slot; displays Trash2 icon (16 px, muted) + "This message was deleted." italic muted; no author actions, no hover quick actions, no copy/delete; accessible name "Message deleted". Content is removed from client state; no hidden text remains in DOM.
- **Sending:** clock icon + "Sending" visually (muted caption) at row end; bubble/body has reduced emphasis? Keep body readable; pending indicator `aria-label="Sending"`.
- **Failed:** row shows a flat tonal wash (`--color-danger-bg-subtle` at low coverage — never a colored left-border card) plus TriangleAlert icon + "Not sent" text and **Retry** (ghost/secondary sm) and **Remove** (ghost sm) buttons. The failure is conveyed by icon + text + wash, not by hue alone. On mobile buttons wrap below the message.
- **Hover/focus actions (desktop):** compact action bar at top-right over the row, appearing on pointer hover and `focus-within` (not only hover): Copy text `IconButton` + More actions `IconButton` (opens DropdownMenu with View profile, Delete message if own). The More button remains keyboard-focusable and visible while focused. On Android: visible More actions `IconButton` (44 px, muted) at row top-right plus long-press (500 ms, cancels on movement > 10 px/scroll) opening an action BottomSheet: View profile, Copy text, Delete message (if own, danger). Long-press has no keyboard requirement; the More button is the accessible path.
- **New messages while scrolled up:** handled by MessageList, not MessageItem; a floating "New messages" button (rectangular `radius-md` 6 px, secondary/elevated surface + shadow-2, ArrowDown icon) sits above the composer inside the content pane. Avoid pill-shaped floating controls.

**States:** default ungrouped, grouped, hover, focus-within, own, edited, pending, failed, tombstone, highlighted, action menu open, long-press pressed. Loading skeleton is a separate `MessageSkeleton` internal pattern (6 rows, no shimmer under reduced motion).

**Accessibility & semantics**

- Message list uses `role="list"`; MessageItem is `role="listitem"` containing an `<article>` with an accessible name "Message from {author} at {full time}" and description "edited" / "deleted" / "Sending" / "Not sent" as applicable. Tombstones keep `role="listitem"` so list structure stays stable.
- Author name is a button-styled link opening the profile; it must be keyboard reachable. Message body is not a tab stop (plain text); links inside content (if auto-linked later) are focusable. More/Copy/Retry/Remove are real buttons with labels ("Copy message", "Message actions", "Retry sending message", "Remove unsent message").
- Hover-only controls are duplicated by `focus-within`, so tabbing into the message reveals them. On touch, long-press is duplicated by the visible More button.
- Timestamps include the date in the accessible name and `title`; visible format is locale-aware short time (e.g., "2:41 PM"). The "(edited)" marker is not the only indication without a timestamp: description includes "edited".
- Message content: plain text with preserved line breaks, `overflow-wrap: anywhere`, max 2,000 characters, no HTML/markdown rendering in v1 (prevents injection). Do not use `aria-live` on individual rows; MessageList/parent handles new-message announcements.

---

### 2.18 DateDivider

**Purpose:** mark the beginning of a calendar day in the message list.

**Props:** `date` (ISO date or Date), optional `label` override, optional `isNewDivider`? (separate MessageList element).

**Anatomy:** horizontal 1 px `--date-divider-line` rule on both sides of a centered label chip (`caption`, 600 weight, muted; optional subtle surface, `radius-sm`); label: "Today", "Yesterday", weekday + date ("Friday, December 18"), or full date with year when not current year. Full date is in the accessible label and `title`.

**Behavior & states:** static, non-interactive, not focusable. Not sticky by default (the content header is the only sticky element); can become sticky only if it does not cover message hover actions. `role="separator"` with accessible name "Messages from {full date}"? Use a heading-like group label: `<div role="heading" aria-level="3">` reading "Today, December 20" or `<time>` within; simpler: `<time datetime="…">` inside a labelled divider with `role="separator" aria-label="Messages from {full date}"`, and visible text. Reduced motion irrelevant. Localized date formats; no hard-coded month names in component logic.

---

### 2.19 TypingIndicator

**Purpose:** ambient indication that other users are composing in the current text channel.

**Props:** `users: Array<{ id, displayName }>`; `maxVisible` (default 2). Parent debounces: show only after 300 ms of first typing, hide 5 seconds after last signal or when channel changes; exclude self; ignore stale events.

**Anatomy:** reserved single line above the composer (height 24 px, does not shift layout) with animated three-dot glyph (decorative, `aria-hidden`) + text:
- 1 user: "Alex is typing…"
- 2 users: "Alex and Sam are typing…"
- 3+ (with maxVisible 2): "Several people are typing…"

**States:** hidden (empty users), visible with 1/2/many. Under reduced motion, dots render static (no bounce); text remains. Not shown for self.

**Accessibility:** Visual line is supplementary; use a separate visually hidden `aria-live="polite"` region that announces typing state only when it transitions from hidden to visible (not on every dots tick, not on each keystroke). Do not re-announce every few seconds while the same users remain typing; reset when hidden. Avoid placing this live region inside the message log.

---

### 2.20 VoiceControlBar and VoiceMiniBar

**Purpose:** persistent proof of voice connection and its controls. `VoiceControlBar` is docked at the bottom of desktop/compact content; `VoiceMiniBar` is the Android slide-up bar that expands into the voice BottomSheet.

**Desktop `VoiceControlBar` props**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `channelName` | `string` | **required** | "Lounge". |
| `participantCount` | `number` | **required** | Shows e.g., "3 connected". |
| `connectionState` | `"connected" \| "reconnecting"` | **required** | Bar only renders in connected/reconnecting states; connecting/cancel states live in the channel view. |
| `muted` / `deafened` | `boolean` | `false` | Local UI states. |
| `onOpenChannel` | `() => void` | — | Left status block is a button: opens the voice channel view ("Lounge"). Label "Open voice channel Lounge". |
| `onToggleMute` / `onToggleDeafen` / `onDisconnect` | `() => void` | **required** | — |

**Desktop anatomy (64 px tall; `--voice-bar-bg` surface-2 with a 1 px top hairline, not a floating card):** left: AudioLines icon in the honey `--color-presence-voice` accent + two-line block (line 1 channel name in primary text, 600; line 2 "Voice connected · 3 connected" in secondary text, or "Reconnecting voice…" with spinner) + ChevronUp/right affordance to open channel. Right: Mute toggle (neutral ghost IconButton, Mic/MicOff; label "Mute microphone", `aria-pressed`; muted state uses neutral surface + icon swap + status text, never destructive vermilion), Deafen toggle (Headphones/HeadphoneOff; label "Deafen", `aria-pressed`), visible **Disconnect** button (`danger-outline` tonal vermilion, 6 px radius, `sm`/`md`, PhoneOff icon; accessible name "Disconnect from {channel}"). Hover tooltips include shortcut "Ctrl+Shift+M" on mute. Status changes announced via live region ("Connected to Lounge", "You are muted", "Reconnecting voice…"). While `reconnecting`, Mute/Deafen are disabled with tooltip "Reconnecting voice…", Disconnect remains active; playing/receiving audio is paused. While connected and muted, a persistent muted mic icon is shown; while deafened, mic button shows muted and is disabled with explanation "Undeafen to change your microphone." (per UX F-07).

**Android `VoiceMiniBar` props:** `channelName`, `participantCount`, `connectionState`, `muted`, `deafened`, `onExpand` (opens BottomSheet), `onToggleMute`, `onToggleDeafen`, `onDisconnect`. Anatomy (56 px + bottom safe-area handling; docked above tab bar on root tabs, at bottom edge on pushed screens): left expand button (~flex 1) with AudioLines + one-line channel name (truncate) + tiny count; trailing 44×44 icon buttons for Mute, Deafen, Disconnect (danger-ghost icon button with PhoneOff; label "Disconnect from {channel}"). Whole bar slides up 180 ms decelerate (reduced motion: instant/fade). Icon states mirror desktop (pressed, swap icons, disabled while reconnecting except Disconnect); a tiny live/speaking indicator dot next to the channel name. Tapping the left region or swiping up opens the expanded sheet; icon buttons do not trigger expansion.

**Expanded voice sheet (composition, Android):** BottomSheet with title "{channelName}" + "Voice connected" status (or "Reconnecting voice…"), participant tiles (wrap/grid), large controls row: **Mute** (neutral toggle, label + icon), **Deafen** (neutral toggle, label + icon), **Disconnect** (tonal `danger-outline`: vermilion PhoneOff icon + label on `danger-bg-subtle` with a 1 px `danger-border`; radius 6 px, ≥ 48 px height); secondary text button "View channel" closes the sheet and navigates to the voice channel view. Closing sheet never disconnects. Buttons ≥ 48 px; labels always visible in the sheet (not icon-only). Focus/accessibility per BottomSheet; live region announcements as on desktop.

**States:** see §4.1 state matrix. MiniBar/desktop bar do not render in disconnected state. Bar overlaps content only as a layout row (no content hidden behind it): desktop shell reserves the row; mobile reserves space above bottom chrome; message list bottom padding adjusts when the bar is visible so the newest message and composer are never obscured.

---

### 2.21 VoiceParticipantTile

**Purpose:** participant tile in a voice channel view, voice sheet, and active voice-call stage (visual variant).

**Props / variants**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `user` | `{ id, displayName, avatarColor }` | **required** | Initials avatar 64–72 px centered. |
| `isSelf` | `boolean` | `false` | Shows "You" badge/label. |
| `isSpeaking` | `boolean` | `false` | Animated ring around avatar (2–3 px `--color-presence-speaking`, Cordial family); static solid 2 px ring under reduced motion. |
| `muted` | `boolean` | `false` | MicOff icon + "Muted" text (visible text on md/lg tiles, icon + accessible label on sm). |
| `deafened` | `boolean` | `false` | HeadphoneOff icon + "Deafened" text; also implies muted styling for audio. |
| `reconnecting` | `boolean` | `false` | Small warning/clock cue + "Reconnecting" text; speaking ring off. |
| `size` | `"sm" \| "md" \| "lg"` | `"md"` | `sm` for sheet compact list (40 px avatar, single-line row); `md` grid tile (~4:3, min 140 px); `lg` center stage for voice call. |
| `onOpenProfile` | `() => void` | — | Optional: clicking the tile opens profile; if provided, tile is a button with accessible name "{name}, {presence/state}, {muted/deafened/speaking}, You". |

**Anatomy:** tile surface-2, 1 px subtle border, radius lg (8 px), centered avatar with speaking ring, name (`heading-sm`/`body-md` 600), optional "You" badge (neutral tag, `radius-sm`), status line in secondary text with neutral MicOff/HeadphoneOff icons and visible labels ("Muted", "Deafened") where space allows. Mute/deafen icons use `--color-text-secondary` — never vermilion or Cordial — because being muted is a normal state, not an error or an action. In `sm` row: avatar 40 px + name + icons + "You" inline.

**States:** idle, speaking, muted, deafened, muted+deafened, self, reconnecting, empty (tile not rendered; parent shows EmptyState for zero participants). Speaking ring is visual only and paired with visually hidden "Speaking" status in the tile's accessible label; do not announce speaking changes through a live region. Mute/deafen do not alter the presence label. Self tile persists even when alone; parent shows "Waiting for others to join" helper below the grid or empty-state copy per UX_SPEC.

**Accessibility:** if clickable, `<button>` with full state label; icons `aria-hidden` and accompanied by visible/screen-reader text; text contrast uses primary/secondary; no state is conveyed by icon color alone. Grid container is a list (`role="list"`) with tiles as list items; reading order matches visual order (left-to-right, top-to-bottom). On Android tiles are not drag targets.

---

### 2.22 CallOverlay

**Purpose:** app-modal surface for 1:1 voice and video calls: incoming ring, outgoing ring, connecting, active call, reconnecting, and disposition states.

**Props / variants**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `callState` | `"incoming" \| "outgoing" \| "connecting" \| "active" \| "reconnecting" \| "ended"` | — | Overlay renders (`open`) for all non-idle states. |
| `kind` | `"voice" \| "video"` | — | Determines incoming label, permission needs, active stage/controls. |
| `peer` | `{ id, displayName, username, avatarColor }` | **required** | Remote user. |
| `direction` | `"incoming" \| "outgoing"` | — | For ringing copy. |
| `muted` / `cameraOn` | `boolean` | `false` / `kind === "video"` | Local media state. In voice calls camera control is absent; `cameraOn` ignored. |
| `durationSeconds` | `number` | `0` | Active call timer; formats mm:ss (h:mm:ss after 1 h); tabular numerals; not a live region. |
| `remoteVideo` / `localVideo` | media stream or `null` | — | Video only; `null` renders avatar/off states. Local video is mirrored and `aria-hidden`. |
| `remoteCameraOff` | `boolean` | `false` | Shows peer avatar + "{Name}'s camera is off". |
| `disposition` | `"no-answer" \| "declined" \| "unavailable" \| "remote-ended" \| "connection-lost" \| "canceled"` + optional message | — | For `ended` state; auto-dismiss after 1.5–2 s or on **Close** (no-answer/declined/unavailable/remote-ended). `connection-lost` follows F-08/09 dismissal rules. |
| `permissionAlert` | `{ kind: "mic" \| "camera" \| "both"; message; canContinueVoiceOnly?: boolean }` | — | Inline alert in overlay (or pre-call surface) with **Try again** and **Continue voice only** (camera-denied video calls). |
| `onAccept` / `onDecline` / `onCancel` / `onEnd` | callbacks | — | — |
| `onToggleMute` / `onToggleCamera` | callbacks | — | Video only camera. |
| `onDismiss` | callback | — | For ended state close. |
| `onOpenSettingsHelp` | callback | — | For blocked permissions ("Open settings" Android / help desktop). |

**Visual states & layouts**

1. **Incoming (`incoming`, voice or video):** full-viewport stage (`--color-stage-bg` `#11100D` in both themes); centered `--call-card-bg` column (opaque `#27211B` fallback, 1 px `--call-card-border`, `radius-xl` 12 px on desktop; full-bleed on Android) with 112 px Avatar, display name (`heading-lg`, stage text `#F4EEE3`), `@username` (`--color-stage-text-secondary`), label "Incoming voice call" or "Incoming video call" (`body-lg`), and two large buttons: **Decline** = tonal `danger-outline` (vermilion PhoneOff + label on `danger-bg-subtle` with 1 px `danger-border`) and **Accept** = Cordial `primary` (Phone/Video + label). Buttons sit side-by-side with ≥48 px height and flex:1 on both platforms; at ≤320 px keep side-by-side if each remains ≥ 120 px, otherwise stack Accept above Decline full-width at 48 px. No Close X, no scrim-click dismiss, Esc/Back ignored. Initial focus on the heading container (`tabindex=-1`); Tab goes to Decline then Accept. Slow 2 s avatar breathing ring uses `--color-presence-speaking`; static ring under reduced motion.
2. **Outgoing (`outgoing`):** same stage/card, copy "Calling {display name}…" / "Ringing…" with a small progress indicator; single **Cancel** = `secondary` button (neutral, PhoneOff icon; not tonal vermilion because canceling before answer is not destructive). Esc/Back or focused Cancel cancels. Initial focus on the heading container (avoids accidental Enter-cancel); Tab reaches Cancel. Live region announces "Calling {name}" then "Ringing".
3. **Connecting (`connecting`, after accept/connecting media):** stage with peer avatar/name and "Connecting…" + subtle spinner; single **End call** button (tonal `danger-outline` while media is not yet active) available. No mute/camera controls until media is ready.
4. **Active voice call:** centered opaque card (max 560 px desktop; full-bleed on Android; `--call-card-bg` + hairline) with large remote avatar (112–160 px) and speaking ring, remote name, "Connected" + duration timer (tabular), status line "You are muted" in stage secondary text when muted, and bottom control cluster: **Mute microphone** toggle (52–56 px neutral circular control on stage: `#27211B` bg + hairline; Mic/MicOff icon, `aria-pressed`; when muted uses neutral `surface-3` background + MicOff slash + visible status text "You are muted", never vermilion) and **End call** (solid vermilion `--call-end-bg` `#A8321D`, 52–60 px, 6 px default button radius or circle only inside this overlay cluster, PhoneOff icon + explicit "End call" label, white text 6.69:1). Camera control absent. No local self tile. Esc/Back ignored. If remote mutes, show MicOff + "Muted" near the remote name. Local mute toggles announce "You are muted"/"Microphone on".
5. **Active video call:** remote video (`object-fit: cover`) fills the viewport over the dark stage (`--color-stage-bg` `#11100D` letterbox in both themes). Remote camera off shows peer avatar + "{Name}'s camera is off" on `#27211B` with stage text. Header and bottom controls sit on the functional neutral ink scrim `--color-stage-scrim` (black-to-transparent, never colored or brand-decorative), padded for safe areas. Header: remote name, "Connected · 02:14" (tabular), optional neutral status chip "You are muted". Local self-view PiP: 120×160 px desktop top-right / 96×128 px Android, mirrored, 2 px light border, `radius-lg` (8 px), `aria-hidden` (decorative; camera control conveys state); when camera is off, show a "Camera off" placeholder in stage secondary text. Bottom control cluster: Mute toggle, Camera toggle, End call (solid vermilion `#A8321D`, larger 60 px, PhoneOff + "End call"). Mute/Camera controls are neutral stage circles (52–56 px) with icon swap + `aria-pressed` + short visible labels beneath icons on Android; desktop shows tooltips. On narrow landscape Android (<480 px height guard), reduce padding but keep controls ≥ 44 px and visible.
6. **Reconnecting (`reconnecting`):** same active layout with an opaque status chip "Reconnecting call…" + spinner; **End call** stays active; media toggles are disabled with explanation "Reconnecting call…". Announce via `role="status"`.
7. **Ended (`ended`):** stage shows disposition copy: "No answer", "Call declined", "{Name} ended the call.", "Call ended — connection lost.", or "Unavailable" + helper ("@{username} is offline." / "@{username} is on another call."), with **Close** when auto-dismiss is not immediate. Connection-lost copy stays until dismissed or 2 s; auto-dismiss rules per UX F-08.

**Permission alerts:** rendered inside the overlay stage (replacing ringing controls for outgoing if microphone is blocked → call not placed; "Try again" / "Close"); for video-call camera denial, show message with **Try again** and **Continue voice only** (call continues with video UI? Per UX F-09, caller can continue voice only; keep active call as `kind="video"` with cameraOn=false, remote sees avatar; local camera toggle remains). Callee accepting video with camera denied gets the same continue-voice-only choice before/inside active call; microphone denial declines the call.

**Accessibility & behavior**

- Overlay rendered via portal at `--z-call-overlay`, shell inert, focus trapped. `role="dialog" aria-modal="true" aria-labelledby` (peer name/heading) and `aria-describedby` (call state/disposition). Initial focus: heading container for incoming/outgoing (explicit button press required), first control/heading for active; focus stays within overlay; on close, return focus to the original invoker or content heading.
- Esc/Android Back are ignored for incoming and active/reconnecting calls; Back/Esc cancels outgoing ringing; Esc closes ended dialogs only if **Close** is present. Scrim click never declines/ends.
- Live region (`role="status"` polite, `role="alert"` for permission/connection errors): "Incoming voice call from {name}", "Calling {name}", "Ringing", "{Name} accepted the call", "Connected", "You are muted", "Reconnecting call", "Call ended — connection lost". Do not announce the duration each second.
- Video elements: `playsInline`, `muted` for local preview; remote audio always plays (muted locally only when the user mutes/deafens on their device). Captions/transcripts are out of scope; never render fake CC controls. Self-view is `aria-hidden="true"`; the stage exposes an accessible remote name/state description.
- Toggle semantics are consistent across voice and video: the Mute control's accessible name is always **"Mute microphone"** with `aria-pressed="true"` when muted; the visible status text "You are muted" is a separate status line (not part of the toggle's accessible name). The Camera control's accessible name is always **"Camera"** with `aria-pressed="true"` when the camera is on; visible status text reads "Camera off" when off, and the desktop tooltip describes the next action ("Turn camera off" / "Turn camera on"). Icons swap (Mic/MicOff, Video/VideoOff) and neutral pressed surfaces do the visual work; no toggle uses vermilion, so "off" never reads as an error.
- Touch targets: 52–60 px controls with ≥ 12 px gaps; desktop 48–52 px. All controls reachable by Tab; no drag gestures. Safe-area insets for top header and bottom controls.
- 30-second ring timeout and disposition transitions are driven by parent/server; overlay only reflects state and calls `onDismiss` when auto-dismiss timer completes.

---

### 2.23 FriendsListItem

**Purpose:** row in the Friends list showing a friend's identity, presence, and 1:1 call entry points.

**Props**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `user` | `{ id, displayName, username, avatarColor }` | **required** | — |
| `presence` | `"online" \| "offline" \| "in-voice" \| "in-call" \| "unknown"` | **required** | — |
| `lastSeen` | string/ISO | — | Optional. |
| `onOpenProfile` | `() => void` | **required** | Identity area click/tap. |
| `onCall` / `onVideoCall` | `() => void` | **required** | 1:1 voice / video. Disabled when friend is offline, already in a call, or the local app is offline (still focusable with reason, `aria-disabled="true"`; label includes reason). |
| `onBlock` | `() => void` | — | Exposed via overflow menu ("Block…") → parent confirm dialog. |
| `callDisabledReason` | `string` | auto from presence/connection | E.g., "@sam is offline." / "@sam is on another call." / "You're offline. Reconnect to start a call." |

**Anatomy**

- Container row: 48 px Avatar with presence badge + identity button (display name 600 + `@username` muted on second line or inline) + `PresenceIndicator` text ("Online", "In voice", "In a call", "Offline · Last seen 2h ago") + trailing actions: Call IconButton (Phone), Video call IconButton (Video), More IconButton (MoreHorizontal; menu: View profile, Block…). Row min-height 64 px desktop / 72 px Android; hover surface wash; no nested buttons.
- On mobile, Call and Video buttons remain directly on the row (≥ 44 px), and row identity opens profile. The visible More button duplicates long-press/overflow.

**States:** online/offline/in-voice/in-call/unknown; call buttons enabled/disabled. Unavailable call controls use `aria-disabled="true"` (never native `disabled`, so they remain focusable), muted neutral icon styling, a reason appended to the accessible name ("Call Sam, unavailable: Sam is offline" / "Sam is on another call"), and a desktop tooltip with the same reason. Activating an unavailable control does not place a call; it announces the reason in the polite live region (mobile) so touch users can discover why. Hover, focus-visible, menu open. Loading skeleton row = avatar circle + two text bars + two neutral button placeholders.

**Accessibility:** identity button accessible name "Open profile for {display name}, @{username}, {presence label}". Call buttons labelled "Call {display name}" / "Video call {display name}", with unavailable reason appended when disabled. Presence uses icon + text, not avatar color alone. Focus order per row: identity → Call → Video call → More; list scrolling is container-level.

---

### 2.24 FriendRequestItem

**Purpose:** incoming or outgoing friend request row in Friends → Pending.

**Props**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `request` | `{ id, user, direction: "incoming" \| "outgoing", createdAt? }` | **required** | — |
| `onAccept` / `onDecline` | `() => void` | required for incoming | — |
| `onCancel` | `() => void` | required for outgoing | — |
| `pendingAction` | `"accept" \| "decline" \| "cancel" \| null` | `null` | Busy state for inline spinner/disabled buttons. |
| `onOpenProfile` | `() => void` | — | Identity area click. |

**Anatomy**

- Incoming: Avatar (48, no presence guaranteed; show presence badge if available) + name + `@username` + copy "Wants to be friends" + actions **Accept** (primary, md/lg) and **Decline** (secondary or ghost; not danger) on the right (desktop) or stacked/wrapping below identity (Android narrow). On mobile, buttons min-height 44 px and Clear labels.
- Outgoing: Avatar + name + `@username` + status with Clock icon "Request sent" (muted/secondary) + **Cancel request** (secondary or ghost, md/lg) trailing. No incoming actions.
- Busy: activated button shows spinner + progress label ("Accepting…" / "Declining…" / "Canceling…"); other actions disabled; row stays until success then is removed by parent with no layout jump beyond removal. Failure: parent shows toast/inline error and restores controls.

**States:** incoming default, accepting, declining; outgoing pending, canceling; focus-visible. No "declined" visual state (row disappears); no undo in v1.

**Accessibility:** Identity button label "Open profile for {name}, @{username}". Action accessible labels include the person's name: "Accept friend request from {name}", "Decline friend request from {name}", "Cancel friend request to {name}". Buttons are real `<button>`s, ≥44 px touch; loading uses `aria-busy` and keeps focus. New incoming requests announced by parent live region ("New friend request from {name}").

---

### 2.25 InviteCodeDisplay / CopyField

**Purpose:** present a community invite code with one-action copy and optional rotate action; used only in Community settings → Invites (owner/admin).

**Props**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `code` | `string` | **required** | Raw code from server; component formats display into groups of 4 (hyphen-separated) if no separators; copy uses exactly the canonical server string (trimmed, no extra formatting). |
| `label` | `string` | `"Community invite code"` | Visible label + group accessible name. |
| `helperText` | `string` | "Anyone with this code can join this community. Share it only with people you trust." | — |
| `onCopy` | `(code) => Promise<void>` | **required** | Uses Clipboard API/Tauri clipboard; success/failure handled by component via state + live region/toast. |
| `onRotate` | `() => void` | — | If provided, renders **Rotate code** button (`danger-outline`); parent opens confirm dialog. |
| `canRotate` | `boolean` | `true` | Disabled when offline with helper "You're offline. Reconnect to rotate the code." |
| `loading` | `boolean` | `false` | Skeleton block in code field; buttons disabled. |
| `error` | `string` | — | Inline ErrorState "We couldn't load the invite code." + **Try again** handled by parent (component renders error if passed). |
| `copyError` | `string` | internal | On clipboard failure shows toast "Couldn't copy. Select the code and copy it manually." Code text remains selectable. |

**Anatomy:** label row (label + "Owner/Admin only" subtle Badge? optional) → copy field row: read-only monospace code well (`--invite-code-bg`, `--invite-code-border` strong, 48 px, radius md, selectable text, optional UserSelectAll on focus? Avoid auto-select on mobile; double-tap selection works) + trailing **Copy** `IconButton` (label "Copy invite code", 44–48 px hit target; icon swaps Copy → Check for 2 s, background briefly success subtle) → helper text → optional **Rotate code** and caption "Rotating invalidates the current code immediately." After copy: live region "Invite code copied." Failure: toast + live region error; code stays selectable.

**States:** loaded, copied (2 s), copying (aria-busy briefly/disabled?), offline (Copy works offline since code is local; Rotate disabled), loading skeleton, load error, copy error, rotated (parent passes new code; announce "New invite code: {code}? Do not read full code aloud by default"—announce "Invite code rotated. The old code no longer works." and focus moves to code field with group label "Community invite code, rotated"). Long codes wrap at group separators within the field up to 2 lines (min-height 48 px grows); Copy remains aligned. Dark/light contrast: code text primary on sunken = 16.6+/15.4+; border strong ≥3.25:1.

**Accessibility:** group is `<section aria-labelledby>` or fieldset-like with visible label; code is `<code>` or read-only `<output>` with `aria-label="Community invite code {spaced groups for screen readers?}"`. Screen readers may read hyphenated codes awkwardly; provide a visually hidden readable grouping (e.g., group-by-group with spaces) while visible shows hyphens. Copy button's accessible name stays "Copy invite code"; success announced via live region "Invite code copied." Rotation confirmation is a destructive Modal owned by the parent; **Rotate code** button is reachable via Tab and marked `aria-haspopup="dialog"`. Offline state does not block Copy.

---

### 2.26 EmptyState

**Purpose:** explain an empty, neutral surface and offer the next step.

**Props:** `icon: LucideIcon`, `title: string`, `body: string`, `primaryAction?: { label, onClick, iconLeft? }`, `secondaryAction?: { label, onClick }`, `size?: "page" | "section" | "inline"` (page = centered large with 64 px icon disc; section = medium; inline = compact for sheets/drawers), `headingLevel?: 2 | 3 | 4` (default 2).

**Anatomy:** centered column (max-width 420 px / body 40ch) with a Lucide icon (28–32 px, `--color-text-muted`) inside a 64 px `surface-2` disc with a 1 px `border-subtle` hairline (not a brand-colored icon), title, body (`body-md`, secondary, centered), and actions row (primary Cordial button + optional secondary; stacked full-width 48 px on Android, side-by-side on desktop). For `size="page"` (No communities, No friends, empty channel/voice), the title uses **Fraunces `display-sm`** (28/34, 600, `WONK 1`, `SOFT 60`, primary text) — this is the one place beyond auth/wordmark where display character appears. For `section`/`inline` sizes the title is UI sans `heading-md` (18/26, 600). Page variant is vertically centered with 80 px top offset on tall desktop viewports; Android top padding ~48 px; content scrolls on short viewports.

**States:** default; loading is not applicable. Offline variants use the same component with only actions valid offline (the parent renders a disabled/hidden action with an explanatory helper rather than a clickable dead button). Empty states are informational, never errors — failures use `ErrorState`.

**Accessibility:** title is a real heading at the configured level (`h2` default) inside `<section aria-labelledby>`; body text is normal text; icon `aria-hidden`; actions are Buttons. Do not auto-focus the empty state on load; focus remains on the channel navigation/content heading. On mobile, actions min-height 48 px. Copy is normative from UX_SPEC §6.3.

---

### 2.27 ErrorState

**Purpose:** communicate a failed load/action with a recovery path, inline within a pane or full-screen for blocking startup errors.

**Props:** `title: string`, `body?: string`, `onRetry?: () => void`, `retryLabel?: string` (default "Try again"), `tone?: "error" | "neutral"` (neutral for offline/no-cache states; error for failures), `variant?: "panel" | "full" | "inline"`, `icon?: LucideIcon` (default TriangleAlert for error, WifiOff for offline tone), `headingLevel?: 2 | 3`, `children?` for extra actions.

**Anatomy:** panel/full: centered column with icon disc (danger subtle bg + danger fg for error; surface-2 + muted for neutral), title (`heading-md`), body (`body-md`, secondary), **Try again** primary/secondary Button with RotateCw icon; optional extra children. Inline: single-line row with icon + message + text-button retry (wraps on narrow widths). Full-page variant constrains width 420 px and centers vertically; respects safe areas.

**States:** default, retrying (button loading label "Trying again…" and disabled, `aria-busy`), offline tone (uses WifiOff; retry enabled when online connectivity is possible/manual refresh; explanatory body). When shown after an action error, the underlying surface remains (do not replace the whole screen for a failed send/delete); full variant only for screen-level load failures.

**Accessibility:** container `role="alert"` when an error appears dynamically in place (inline/panel) so it is announced; full-page initial load errors use `role="alert"` as well when result of an action, or a labelled region (`aria-labelledby` title) when present on first paint. Heading level fits document outline. Retry is a real Button with focus visible. Error text uses icon + danger fg + body copy (never color alone). Timing/requests: clicking Retry disables duplicate presses until settled.

---

### 2.28 ConnectionBanner

**Purpose:** persistent, non-blocking status strip for offline and reconnecting states.

**Props:** `state: "offline" | "reconnecting"`, `onRetry?: () => void`, `message?: string` override (defaults below), `cachedContent?: boolean` (when false, body may show no-cache variant via parent ErrorState).

**Normative copy**

- Offline: **"You're offline — messages will be available when you reconnect."** with WifiOff icon and optional **Retry** button (shown when `onRetry` provided).
- Reconnecting: **"Reconnecting…"** with a small spinner/progress glyph; no Retry button.

**Anatomy & states:** full-width strip in document flow at the top of the content area — desktop/compact directly below the 56 px content header; Android at the top of the screen below the safe-area inset and above the app bar. Content pushes down rather than being overlaid. Flat `--color-warning-bg-subtle` honey surface (no gradient, no shadow), `--color-warning-fg` text/icon, 1 px bottom `--color-warning-border`; min-height 40 px desktop, auto height for up to 2 lines on Android; padding 16 px desktop / 12 px mobile. Retry is a compact secondary/ghost button (min 44 px on touch) labelled "Retry". Reconnecting uses the same surface with a neutral progress glyph (static under reduced motion) and `aria-busy="true"`/status. The banner persists until the state resolves and has no dismiss button. When online returns, the banner unmounts and the parent shows a "Back online." toast (3 s).

**Accessibility:** `role="status"` with `aria-live="polite"` and `aria-atomic="true"` for state transitions; never steal focus when it appears. Retry is next in DOM order after banner text and before content controls. If the offline state also disables the composer, the composer keeps its own helper text via `aria-describedby`. Measured contrast: warning fg on warning subtle is 9.07:1 dark / 5.64:1 light; the focus ring on the subtle surface is 13.14:1 dark (paper ring) / 7.46:1 light (Cordial ring).

**Behavior notes:** the dark/light warning surfaces are warm honey; the WifiOff icon + text carry the meaning so color is never the only signal. On Android the banner shifts the mini-bar/tab bar only through document flow and never overlays controls. Do not animate height; a single 140 ms fade/slide-in is allowed (instant under reduced motion).

---

## 3. Layout specifications

### 3.1 Desktop shell (≥1024 px)

```text
Outer shell grid:
columns: 72px | 240px | minmax(0, 1fr) | [240px optional member list]
rows:    minmax(0, 1fr) | [auto: 64px voice bar when connected]

+----------------+----------------+------------------------------+----------------+
| Community rail | Sidebar        | Content column               | Member list    |
| (col 1)        | (col 2)        | (col 3)                      | (col 4)        |
| rows 1 / -1    | rows 1 / -1    | row 1: header 56px + body    | row 1          |
|                |                | row 2: voice bar spans col 3 / -1 when visible    |
+----------------+----------------+------------------------------+----------------+
```

- **Grid tracks:** rail fixed 72 px; sidebar fixed 240 px; content `minmax(0, 1fr)` (the `minmax(0, …)` is required so long message content cannot force overflow); member list fixed 240 px when open. The voice bar row spans `grid-column: 3 / -1` so it extends beneath the content and optional member list, matching UX_SPEC.
- **Row structure:** header 56 px fixed at the top of the content column; body scroll area `minmax(0, 1fr)`; text channel composer occupies a bottom auto row inside content column (above the voice bar row when voice bar spans below). When voice bar is visible, the content column's body + composer area must leave the bar's 64 px row free; the message list's bottom padding includes 16 px plus clearance for the floating new-messages button.
- **Member list:** rendered only when a channel is open, at ≥1024 px; default open at ≥1280 px, closed at 1024–1279 px; toggled from content header via `aria-expanded` / `aria-controls`. It has its own vertical scroll and does not scroll with messages.
- **Scrolling containers (desktop):** `body`/shell does not scroll (`height: 100dvh; overflow: hidden`). Independent scroll areas: rail community list, sidebar channel/Friends list, message list, member list, voice tile grid, settings dialog body, invite/members/channels panels. Each uses `overscroll-behavior: contain` and visible thin scrollbars on desktop (styled neutral, still high enough contrast). Content header, composer, voice bar, and user panel stay fixed.
- **Overlay views:** Friends, Settings, Community settings, profile, Join dialog are centered overlays or content views as specified. Overlays use fixed positioning + portal above shell; no layout shift of the shell. Confirm dialogs and destructive flows use `sm` width (400 px) centered.
- **Minimums:** at widths 1024–1100 px, if member list is open the content width is 1024 − 72 − 240 − 240 = 472 px; still usable. Below 1024 px compact rules apply.

### 3.2 Compact shell (768–1023 px)

- Grid: `64px | [240px when open, 0 when closed] | minmax(0, 1fr)`; voice bar spans from after the rail (or sidebar, depending on design) — per UX_SPEC: spans from the rail's right edge (or sidebar's right edge if open) to the window edge? UX_SPEC §4.3 says "Voice bar spans from the rail's right edge (or sidebar's right edge if open) to the window edge." To keep consistent, implement voice bar row as spanning content columns only when sidebar is open? Let's define simply: compact voice bar spans from the sidebar's right edge when the sidebar is open, and from the rail's right edge when the sidebar is closed. It never covers the sidebar drawer if the drawer is later opened.
- Sidebar is a collapsible 240 px column; if opening it would reduce content below 360 px, it becomes an overlay drawer (absolute/fixed over content, scrim optional, focus moved into drawer, closed via Close/backdrop/Esc). Persist open/closed for the window session.
- Member list is always an overlay drawer (280 px, right side) with a scrim on mobile-like overlay? It can slide over content, focus moved to drawer, trap focus (non-modal? Treat as a modal-like drawer with Esc/close and scrim; simplest accessible behavior). Content header's member button shows `aria-expanded`.
- Touch-capable compact devices keep 44 px targets even when using desktop layout; only hit sizes change, not layout tracks.

### 3.3 Android single pane (<768 px or coarse pointer + height <480 px)

- **Vertical structure (root tab screen, e.g., Communities/Friends/You):** `100dvh` grid rows: `minmax(0, 1fr)` content → `[56px voice mini-bar when connected]` → `56px + safe-bottom tab bar`. Top safe-area inset padded inside the screen/app bar; scroll content includes bottom padding so last row is not hidden behind mini-bar. ConnectionBanner sits above the screen app bar in flow (within safe-area top).
- **Pushed screen (chat, voice channel, settings subpage, community settings):** grid rows: `minmax(0, 1fr)` content (+ minimum composer row for chat) → `[56px mini-bar when connected, plus safe-bottom if no tab bar]`; app bar 56 px + top safe inset contains Back; no tab bar. Chat screen: app bar / message list scroll / typing line 24 px / composer row (auto height, min 56 px, + safe-bottom when keyboard closed; composer sits above keyboard when open). Use `100dvh` and resize handling so the composer never hides under the keyboard.
- **Bottom tab bar:** 3 equal columns (`Communities`, `Friends`, `You`), 56 px + safe-bottom; icon 24 px + label `caption`/`label-sm`; active state brand color + filled/active icon variant + label weight 600 + top 2 px indicator; inactive secondary. Tab bar has `role="tablist"`? Primary navigation should be `<nav aria-label="Primary">` with buttons/links and `aria-current="page"`; it's navigation, not ARIA tabs. (Use nav semantics.) Friend pending count appears as a Badge on the Friends tab with accessible label.
- **Community switcher header:** 56 px + safe top; button spans width (avatar 28 + community name 600 + ChevronDown 20); hit target ≥ 44 px height; opens community switcher BottomSheet (title "Your communities", list rows 56 px, current community marked with Check + "Current", trailing "Join with code" button row with Plus icon).
- **Message list scrolling:** the virtualized or windowed list is the scroll container; pinned-to-bottom threshold 80 px; when keyboard opens, keep the composer and newest message visible (scroll to bottom if pinned). The floating "New messages" button (rectangular, `radius-md` 6 px) sits 12 px above the composer inside the content area; a `position: sticky` alternative must not cover the last message beyond added bottom padding.
- **Safe-area equations:** mobile app bar padding-top = 12 px + safe-top; tab bar content height 56 px + safe-bottom; mini-bar bottom padding/host offset includes safe-bottom when it is the bottom-most element; bottom sheet padding-bottom = 16 px + safe-bottom; chat composer padding-bottom = 8 px + safe-bottom (when keyboard closed; when keyboard open, the inset is effectively handled by the resized viewport, but device-specific bottom insets may still apply).
- **Modal-like panels (community switcher, voice sheet, action sheets, profile sheet):** BottomSheet at root; scrim above tab bar/mini-bar; sheet body scrolls; interaction behind disabled/inert; focus trap; safe bottom.
- **Landscape guard:** phone landscape (<480 px height, coarse pointer) stays in mobile single pane; app bar and composer compact paddings but targets remain ≥44 px; call overlay controls remain reachable without scrolling (video controls sit on the bottom functional ink scrim; voice card scales with viewport height).
- **Orientation & large width:** Android tablets/foldables ≥768 px width (and ≥480 px height) use compact/desktop layout; touch target minimums still apply.

### 3.4 Scrollbar and scrolling behavior

- Custom scrollbars are thin (8 px) and only shown on hover/scroll on desktop; mobile uses native overlay scrolling. Styled thumb: neutral-700 dark / neutral-300 light; minimum contrast against track not required for scrollbars under WCAG 2.2, but keep visible.
- Preserve scroll positions per channel/view for the session: switching from #general to #random and back restores the previous scroll offset and loaded messages; rail and sidebar preserve their own scroll offsets.
- When loading older messages at the top, preserve visual anchor (measure scrollHeight before prepend and adjust scrollTop) to prevent jumping.
- Overscroll bounce is disabled in app shell (`overscroll-behavior: contain`); pull-to-refresh is not used.

### 3.5 Responsive component adjustments (summary)

| Component | Desktop | Compact | Android |
|---|---|---|---|
| Button | md 40 / sm 32 | md 40; 44 min if touch | lg 48 for primary; 44 min for inline/small |
| IconButton | 36 (32 sm) | 36; 44 on touch | 44 min |
| TextField | 40 height, 14 px | 40; 44+ on touch (16 px text if touch) | 48 height, 16 px text |
| Sidebar / rail | 240 + 72 fixed | 240 collapsible + 64 overlay drawer | Not persistent; switcher + channel list screen |
| Member list | Optional 240 column | 280 overlay drawer | Full-height panel/sheet |
| Tabs | underline/vertical | underline/vertical | underline scrollable or segmented; 44+ targets |
| DropdownMenu | Floating menu | Floating menu | Action BottomSheet |
| Modal | Centered dialog | Centered dialog, 48 px gutters | Full-screen push or BottomSheet (confirms) |
| Voice controls | Docked 64 px bar | Docked 64 px bar | 56 px mini-bar + BottomSheet |
| Message actions | Hover/focus action bar + More menu | Same | Visible More button + long-press action sheet |
| Toast | Bottom-right stack | Bottom-right stack | Top-center, safe-area aware |
| FriendsListItem | Row with trailing call/menu buttons | Same | Row ≥72 px; ≥44 buttons; More action sheet |

---

## 4. State matrices

### 4.1 Voice connection states (bar/mini-bar, channel view, and controls)

| State | Trigger | Bar / mini-bar | Channel view primary area | Mute toggle | Deafen toggle | Disconnect | Live region / copy |
|---|---|---|---|---|---|---|---|
| **Disconnected** (not rendered) | Not connected, or after Disconnect / force-disconnect | Hidden (no bar/mini-bar) | `EmptyState` or participant grid + **Join voice** (or **Switch here** if connected elsewhere) | Not shown | Not shown | Not shown | — |
| **Requesting permission** | User activates **Join voice** / **Switch here** and OS mic permission not yet granted | Hidden | CTA disabled, label "Requesting microphone access…"; Cancel available | Not shown | Not shown | Not shown | "Requesting microphone access…" |
| **Permission denied / no mic** | OS denies or no device | Hidden | Inline danger/warning alert with copy + **Try again** / **Open settings** (Android permanent) or **Try again**; no auto-retry | Not shown | Not shown | Not shown | Alert announced via `role="alert"` |
| **Connecting** | Permission granted (or already granted), media connecting | Hidden until connected | Status "Connecting…" with Cancel | Not shown | Not shown | Cancel available | "Connecting to {channel}…"; cancellation toast "Voice connection canceled." |
| **Connected** | Media connected, user joined | Visible: channel name, count, state "Voice connected" / "Voice connected · {n} connected"; desktop full bar, mobile mini-bar | Tiles with speaking rings; status "Connected"; CTA region replaced by status + Disconnect (sheet/mini-bar also present) | Enabled, reflects muted; toggles local mic + icon/label; does not change presence | Enabled; deafen=true forces mic muted and disables Mute toggle with tooltip "Undeafen to change your microphone." | Enabled tonal `danger-outline` with PhoneOff + label (desktop bar and sheet) / `danger-ghost` icon button with accessible label (mini-bar); ends capture, removes bar, removes user from channel; optional toast "Disconnected from {channel}." | On join: presence change; "Connected to {channel}"; on mute "You are muted"/"Microphone on"; on deafen "Deafened"/"Undeafened" |
| **Switching channels** | User activates **Switch here** while connected | Desktop bar shows "Connecting…" and new channel name once switched; mobile mini-bar keeps current until switched, then updates; a Cancel option is offered in channel view until settled | Target channel shows "Connecting…" + Cancel; previous channel remains until switch succeeds | Disabled during switch (label "Connecting…") | Disabled during switch | Enabled? During switch, Disconnect cancels switch and leaves voice; label still "Disconnect from {currentChannel}" | On success: toast "Switched to {newChannel}."; on failure: "Reconnecting voice…" for original or disconnected error |
| **Reconnecting** | Transport loss or switch failure; retries up to 15 s | Visible: status "Reconnecting voice…" + subtle progress; channel name retained; mobile mini-bar shows reconnecting state | Voice bar status; channel view tiles dim? Keep tiles but show status row "Reconnecting voice…"; mic transmission paused | Disabled with tooltip "Reconnecting voice…" | Disabled with tooltip "Reconnecting voice…" | Enabled | Announce "Reconnecting voice…" once; if restored, "Voice reconnected"; after 15 s → disconnected error |
| **Disconnected error** (after retries) | Reconnect window expires | Hidden | Alert/dialog "Voice disconnected" / "Check your connection and try again." with **Reconnect** (disabled if offline with helper "You're offline.") and **Dismiss**; focus moves to alert heading; bar gone | Not shown | Not shown | Not shown | `role="alert"`; on Reconnect, re-enter Requesting permission flow if needed (explicit action) |
| **Channel unavailable / deleted** | Event while connected or joining | Hidden | Toast "This voice channel is no longer available." / "This channel was deleted."; navigate to channel list; controls gone | Not shown | Not shown | Not shown | Toast/live region |

Notes: Mute/deafen are local-only and never alter the presence label ("In voice"). Deafen implies mic muted; the Mute button shows the muted icon and is disabled while deafened. The desktop bar and mobile mini-bar only appear from Connected onward (including Reconnecting); connecting/denied feedback lives in the channel view/CTA area and live region.

### 4.2 CallOverlay states (1:1 voice and video)

| State | Kind | Overlay content | Controls | Focus / dismissal | Copy |
|---|---|---|---|---|---|
| **Idle** | — | Not rendered. | — | — | — |
| **Outgoing ringing** | voice / video | Peer avatar/name, call progress indicator | **Cancel** (`secondary`, PhoneOff icon) | Initial focus heading; Tab → Cancel; Esc/Back/Cancel cancels; 30 s timeout | "Calling {name}…" → "Ringing…" |
| **Incoming ringing** | voice / video | Peer avatar/name, incoming label, pulsing avatar ring (static reduced motion) | **Decline** (`danger-outline`, PhoneOff) and **Accept** (`primary`, Phone/Video) | Initial focus heading; Tab → Decline → Accept; Esc/Back ignored; 30 s timeout | "Incoming voice call" / "Incoming video call" |
| **Permission alert (outgoing/pre-call)** | voice / video | Dialog-like stage with alert and explanation | **Try again** + **Close** (mic blocked); for video camera blocked: **Try again** + **Continue voice only** | Focus alert heading / Try again; Esc/Close closes if call not placed; Back same | Mic: "Microphone access is blocked. Allow microphone access in your device settings, then try again." Camera: "Camera access is blocked. You can continue with voice only, or allow camera access and try again." |
| **Connecting** | voice / video | Peer avatar/name on opaque stage card + "Connecting…" + subtle neutral progress | **End call** — tonal `danger-outline` (vermilion PhoneOff + label, 52–60 px) while media is not yet active | Esc/Back ignored; End call active; focus heading | "Connecting…" |
| **Active voice** | voice | Centered opaque stage card: remote avatar tile (lg) with Cordial speaking ring, peer name, "Connected", duration (tabular), neutral "You are muted" status when muted | **Mute microphone** neutral toggle (Mic/MicOff, `aria-pressed` = muted, visible "You are muted" status; never vermilion) + **End call** (solid vermilion `#A8321D`, PhoneOff + explicit label, 52–60 px). No camera. | Focus heading then controls; Esc/Back ignored; shell inert; End call ends | "Connected" / "02:14"; "You are muted" |
| **Active video** | video | Full-bleed remote video on `--color-stage-bg` (or avatar + "{Name}'s camera is off" on `#27211B`), top header and bottom controls on functional neutral ink scrim `--color-stage-scrim`, mirrored self-view PiP (`aria-hidden`), 8 px radius | **Mute microphone** toggle (`aria-pressed` = muted), **Camera** toggle (`aria-pressed` = camera on; accessible name "Camera"; visible status "Camera off" when off; neutral controls with icon swap), **End call** (solid vermilion `#A8321D`, PhoneOff + label, larger 60 px) | Same as active voice; controls reachable via Tab; self-view decorative; safe-area padding | "Connected · 02:14"; "Camera off" status; "You are muted"; camera permission toast if re-enable fails |
| **Reconnecting** | voice / video | Active layout with opaque status chip/banner "Reconnecting call…" + neutral progress; End call always available | **End call** enabled (solid vermilion, PhoneOff + label); Mute/Camera disabled with explanation "Reconnecting call…" | Esc/Back ignored; focus retained on End call/heading; 10 s window then ended(connection-lost) | "Reconnecting call…" |
| **Ended — no answer** | either | Centered disposition text | **Close** (optional if auto-dismissing) | Auto-dismiss after 2 s; Close immediately; focus returns to invoker | "No answer" |
| **Ended — declined** | either | Disposition text | **Close** (auto-dismiss 2 s) | Same | "Call declined" |
| **Ended — unavailable** | either | Disposition + helper | **Close** (auto-dismiss 2 s) | Same | "Unavailable"; "@{username} is offline." / "@{username} is on another call." |
| **Ended — remote ended** | either | Disposition text | Auto-dismiss after 1.5 s (Close available) | Same | "{Name} ended the call." |
| **Ended — connection lost** | either | Disposition text | **Close** (auto-dismiss 2 s if not yet dismissed; copy persists until dismissed if triggered from alert? UX: "Call ended — connection lost." and dismiss; allow Close + auto 2 s) | Same | "Call ended — connection lost." |
| **Canceled before answer (callee toast)** | either | Callee overlay dismisses; toast shown | — | Toast non-blocking | "Missed call from {name}." |
| **Camera off (video connected)** | video | Remote tile shows peer avatar + "{Name}'s camera is off"; local self-view placeholder "Camera off"; audio continues | Camera toggle remains enabled to retry; if permission blocked on retry, show toast "Camera access is blocked. Allow camera access in your device settings." and toggle stays off | — | Status chip "Camera off"; self-view not announced |
| **Remote video unavailable** | video | Remote tile shows peer avatar + "{Name}'s video is unavailable." Audio continues | Same as active video | — | Status text |

### 4.3 MessageComposer states

| State | Field | Send button | Helper/above-composer | Notes |
|---|---|---|---|---|
| Empty, online | Placeholder "Message #{channel}", focused or not | Disabled (unless whitespace only) | None | Enter does nothing on empty |
| Typing | Auto-grows to cap | Enabled | Counter appears at ≥ 1,800 chars | Typing signal throttled |
| At limit | Blocks further input | Enabled | Counter "2,000 / 2,000" | Pasted overflow trimmed; helper message |
| Sending (optimistic) | Cleared, keeps focus | Disabled until text entered | None | Pending bubble shows "Sending" |
| Offline | Read-only/disabled, value preserved | Disabled | "You're offline. Reconnect to send messages." | Draft retained; on reconnect editable |
| Channel read-only | Replaced by notice | Not shown | "You don't have permission to send messages in this channel." | Defensive |
| Rate limited | Value retained, temporarily read-only? Keep editable but Send shows countdown/disabled | Disabled | Alert "You're sending messages too quickly. Try again in {seconds} seconds." | Parent clears alert when timer ends |
| Draft restored on channel switch | Previous in-memory value | Per validity | None | Not persisted across restarts |

### 4.4 ConnectionBanner states

| State | Visual | Copy | Action | Live region |
|---|---|---|---|---|
| Online | Not rendered | — | — | Parent toast "Back online." |
| Offline | Warning subtle strip with WifiOff icon | "You're offline — messages will be available when you reconnect." | **Retry** (if handler provided) | `role="status"` polite |
| Reconnecting | Warning subtle strip with spinner (static under reduced motion) | "Reconnecting…" | None | `role="status"` polite |
| Online with no-cache launch (parent full-screen) | ErrorState neutral tone | "You're offline" / "Messages will be available when you reconnect." | **Retry** | `role="alert"` or labelled region |

### 4.5 Presence display matrix

| Status | Dot/badge shape | Indicator icon | Text (with optional last seen) | Token (dark / light) | Mute/deafen affect? |
|---|---|---|---|---|---|
| Online | Solid dot + check mark | CircleCheck (filled-look) | "Online" | green-300 `/` green-700 | No |
| Offline | Hollow ring | Circle | "Offline" or "Offline · Last seen {relative}" | neutral-400 `/` neutral-600 | No |
| In voice | Speaker glyph badge | Volume2 in circle | "In voice" (optionally detail "In voice · Lounge" only where backend exposes it) | honey-300 `/` honey-700 | No |
| In a call | Handset glyph badge | Phone in circle | "In a call" | teal-300 `/` teal-700 | No |
| Unknown (local offline) | Hollow slashed ring | CircleSlash / WifiOff-style | "Presence unavailable while offline" | neutral-400 `/` neutral-600 | No |

### 4.6 ChannelListItem state combinations

| Selected | Unread | Voice participants (voice type) | Self connected | Visual |
|---|---|---|---|---|
| No | 0 / false | 0 | false | Default row, secondary text |
| No | > 0 / true | 0 | false | Primary + 600 name, dot/count; hover wash |
| Yes | 0 / false | 0 | false | `--color-bg-selected`, brand left indicator, primary text, `aria-current="page"` |
| Yes | > 0 / true | 0 | false | Selected plus count/dot + 600 name |
| No | n/a (voice) | n | false | Speaker icon, name, overlapping avatars + count |
| No/Yes | n/a (voice) | n ≥ 0 | true | Brand/presence-voice accent indicator + accessible "You are connected"; selected adds selected background |
| Any | Any | n/a | Any | Never disabled merely because offline; selecting a cached channel remains allowed; joining requires online CTA elsewhere |

---

## 5. Component acceptance checklist (for future implementation)

1. Keyboard-only desktop flow: every action in UX_SPEC §3 can be completed with Tab/Shift+Tab, arrows, Enter/Space, and Esc; focus is always visible and returns correctly after overlays.
2. TalkBack/Android: every icon-only control has an accessible name; every bottom sheet/modal traps and restores focus; all touch targets are ≥ 44×44 px with 8 px spacing.
3. Presence/status always includes icon/shape + text + color; check offline "unknown" state when local client disconnects.
4. Voice consent: opening any channel or the app never calls `getUserMedia`; only Join voice / Call / Video call / Accept triggers permission requests. Denied/blocked paths show required copy and no auto-retry.
5. Voice bar/mini-bar remains visible while browsing other channels; mute/deafen never alter presence; mini-bar expands to sheet without disconnecting.
6. Calls: 30 s ring timeout, Accept (Cordial primary) / Decline (tonal vermilion + PhoneOff) / Cancel (neutral) / End call (solid vermilion + PhoneOff + label while active), Esc/Back ignored for incoming/active, overlay focus trapped, mute/camera off use neutral icon swaps (never vermilion) and retain audio where specified.
7. Message composer: Enter/Shift+Enter desktop, send button mobile, IME composition safe, empty/whitespace disabled, offline helper, 2,000-char limit + counter, drafts per channel in memory.
8. MessageItem: grouped/edited/pending/failed/tombstone states; hover actions duplicated on focus and visible More on mobile; tombstone has no residual content/actions.
9. Banners/toasts: exact offline banner copy, polite live regions, no focus stealing; "Back online." toast after banner unmounts.
10. Reduced motion disables pulses, slides, scaling, typing bounce, and skeleton shimmer; contrast checks from DESIGN_TOKENS pass in both themes.
11. Visual guardrails (`DESIGN_TOKENS.md` §0.4): no cool synthetic gradients, glow, glass blur, emoji icons, pill-shaped buttons/tabs, nested cards, colored left-border cards, or template display sans. Cordial red is used only for primary/active/brand affordances; destructive entries are tonal vermilion with destructive icon + verb; solid vermilion appears only on final destructive commitment (and End call while active). Fraunces appears only in wordmark, auth brand line, page-level empty-state titles, and the app icon; message body stays 16 px system UI.
