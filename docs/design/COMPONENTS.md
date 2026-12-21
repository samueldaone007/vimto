# Vimto Component Specification

**Status:** Phase 0 design baseline  
**Related:** `docs/design/UX_SPEC.md` (flows and copy), `docs/design/DESIGN_TOKENS.md` (values), `docs/design/WIREFRAMES.md` (ASCII layouts).

This document is the implementation contract for the shared React + TypeScript component layer used by both the Windows desktop window and the Android build. Prop names are design-level names; exact TypeScript signatures may be refined during implementation, but semantics, states, keyboard behavior, and accessibility requirements are normative.

Visual values come from the **Cordial Press** signature system in `DESIGN_TOKENS.md` and `BRAND.md`: warm ink/oat-paper neutrals, one deep cordial-red accent and Drop mark, tonal vermilion destructive stamps, **1.5 px ink outlines + hard offset print shadows + 90 ms stamp press**, small radii (2/4/6/8/10 px), numbered Azeret Mono indices, ruled fields, Fraunces display/masthead roles, and seal/folio empty states. See `DESIGN_TOKENS.md` §0 for guardrails, §7 for press mechanics, §10.1 for motif tokens, §12 for component tokens; full motif SVG geometry is in `BRAND.md` §3.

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
| `variant` | `"primary" \| "secondary" \| "ghost" \| "danger" \| "danger-outline"` | `"primary"` | **Primary = Cordial stamp:** Cordial solid fill, 1.5 px `border-ink` outline, 1.5 px larger label/weight, hard `--shadow-print-3`; the only filled red-family action. **Secondary = ink stamp:** surface-2 fill + 1.5 px `border-ink` outline + `--shadow-print-3`. **Ghost = quiet ruled/link action:** transparent, no outline/shadow at rest, hover wash/underline. **danger-outline = default destructive/leave stamp:** tonal vermilion (`--color-danger-bg-subtle` fill, `--color-danger-fg` text/icon + 1.5 px `danger-fg` outline) + `--shadow-print-3`, for Decline, Rotate code entry, Delete community entry, Kick entry, Disconnect, **and the Phase 1 shell's direct Sign out button** (`iconLeft="log-out"`, no confirmation dialog yet). **danger = solid vermilion stamp** (`#A8321D`, white text, ink outline, hard print shadow), reserved for final destructive commitment (Delete/Kick/Rotate confirm, End call while active, future Settings → Account Sign out confirm). Destructive buttons always include a destructive icon (Trash2, PhoneOff, UserMinus, RotateCw, LogOut) plus an explicit verb. |
| `size` | `"sm" \| "md" \| "lg"` | `"md"` | 32 / 40 / 48 px heights. Use `lg` for auth submits and Android full-width CTAs; controls inside cramped panes use `sm` only on desktop. |
| `loading` | `boolean` | `false` | Shows spinner, sets `aria-busy="true"`, disables activation, keeps `loadingLabel` visible. |
| `loadingLabel` | `string` | — | Implemented auth/profile labels: **Sign in** → "Signing in…", **Create account** → "Creating account…", **Save changes** → "Saving changes…"; future example "Joining…". When loading, this replaces the label text (width should be reserved to avoid layout jump). |
| `disabled` | `boolean` | `false` | Uses disabled tokens; `disabled` attribute; excluded from tab order. If disabled for offline state, a visible helper nearby explains why (tooltips on disabled buttons are unreliable). |
| `fullWidth` | `boolean` | `false` | Mobile CTAs and stacked dialog footers. |
| `iconLeft` / `iconRight` | `LucideIcon` | — | 16 px for `sm`, 20 px for `md`/`lg`. |
| `type` | `"button" \| "submit"` | `"button"` | Forms pass `"submit"`. |
| `onClick` | `() => void` | — | — |

**States (Cordial Press stamp):** default/rest = 4 px radius, 1.5 px ink outline, `--shadow-print-3` (2 px for `sm`), no transform. **Hover** (fine pointers only) = variant hover fill + `--press-lift` translate(-1px,-1px) + `--shadow-print-4`. **Active/pressed** = variant active fill + `--press-down` translate(2px,2px) + `--shadow-print-0` (ink stamp lands on paper), 90 ms `--easing-press`. **Focus-visible** = 2 px `--color-focus-ring` outline with 2 px offset overrides the border visually; shadow/transform unchanged; never hidden by the print shadow. **Loading** = variant fill + inline spinner + `loadingLabel`, `aria-busy="true"`, shadow settles to `--shadow-print-2`, activation blocked, focus retained. **Disabled** = surface-3 fill, muted text, `border-subtle` 1.5 px boundary, `--shadow-print-0`, no hover transform. **Full-width** mobile/auth: 48 px height, 16 px label. Ghost buttons have no stamp outline or shadow at rest; hover uses a 1.5 px underline/inset wash; active uses pressed wash; focus ring unchanged. No selected/toggle state — use `IconButton` `pressed` or toggle semantics.

**Accessibility & behavior**

- Accessible name is the visible label. If an icon adds meaning, it is decorative; the label carries the verb.
- Minimum height on touch is 44 px: use `size="lg"` (48 px) or apply the touch-target token to `md` when `(pointer: coarse)`.
- Never put interactive content inside a Button. Destructive entry points use `danger-outline` (tonal vermilion stamp + destructive icon + explicit verb) and never Cordial brand fill. Future destructive actions open a confirmation dialog; the final confirmation button is the only place a `danger` solid vermilion stamp appears (alongside End call while a call is active), with Cancel as `secondary` and initial focus on Cancel. **Phase 1 exception:** the authenticated placeholder shell's header **Sign out** stamp uses `danger-outline` and acts immediately — there is no confirmation dialog yet; the confirm dialog remains the design for future Settings → Account. Error text and validation never use Cordial tokens.
- **Press mechanics:** hover lift is applied only inside `@media (hover: hover) and (pointer: fine)`. Transform is visual only; reserve at least 6 px gutter around stamped buttons inside overflow containers so the 4 px offset and focus ring are not clipped. Under `prefers-reduced-motion: reduce`, hover/active keep the fill/outline change but drop translate/shadow-size animation; under `forced-colors`, drop the print shadow and rely on `border-ink` + system focus. Do not add press transforms to links, tabs or rows (underline/wash only).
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
| `variant` | `"stamp" \| "ghost" \| "solid" \| "danger-ghost" \| "on-overlay"` | `"ghost"` | **stamp** = square ink stamp for visible key controls (slip close, copy invite/code, message actions, auth reveal-field helpers where space allows): 4 px radius, 1.5 px `border-ink`, hard `--shadow-print-2`; press 90 ms (hover lift to print-3 on fine pointers, active collapses). **ghost** = quiet toolbar/list action, transparent at rest, hover wash/underline, no shadow. **solid** = surface-2 stamp-like control where a filled neutral button is needed (uses `--shadow-print-2`). **danger-ghost** = vermilion icon on hover `danger-bg-subtle` (Disconnect on mobile mini-bar). **on-overlay** = opaque neutral stage circle (`--call-control-bg` + 1.5 px stage border + hard print-2) for voice/call overlay controls, circular only in that context. |
| `size` | `"sm" \| "md" \| "lg"` | `"md"` | 32 / 36 (44 touch) / 44 px. Touch targets are always ≥ 44×44 px regardless of visual icon size. Stamp controls keep ≥ 6 px gutter for shadow/focus. |
| `pressed` | `boolean` | — | When defined, renders `aria-pressed` and uses pressed styling (e.g., mute/camera toggles). |
| `tooltip` | `string \| false` | `label` | Desktop hover/focus tooltip; `false` disables (still requires `label`). |
| `disabled` | `boolean` | `false` | Use sparingly; visible helper or `aria-describedby` explains why (e.g., "Undeafen to change your microphone"). |
| `badge` | `ReactNode` | — | Optional small count/indicator; excluded from accessible name unless parent describes it. |
| `onClick` | `() => void` | — | — |

**States:** default, hover, pressed (`aria-pressed="true"`), active, focus-visible, disabled. Stamp variant follows the Button press state table (90 ms, hard shadow → collapsed); ghost variant uses hover wash only. When `pressed` toggles, the icon swaps (e.g., `Mic` ↔ `MicOff`, `Video` ↔ `VideoOff`, `Copy` ↔ `Check` transient) and `aria-pressed` changes; state is conveyed by icon swap + pressed surface + (for overlay call controls) visible state text, never colour alone. A briefly successful copy changes the icon Copy → Check for 2 s and announces via live region.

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
| `type` | `"text" \| "password" \| "url"` | `"text"` | Password renders the show/hide `IconButton` inside the field (`aria-label` "Show password" / "Hide password", `aria-pressed`); `url` is used for Avatar URL with `inputMode="url"`. Future search fields may add a search icon. |
| `variant` | `"ruled" \| "boxed" \| "code"` | `"ruled"` | **Cordial Press field variants:** `ruled` = auth/profile single-line default (label row with optional mono index, transparent input on the slip surface, 1.5 px bottom `border-ink` rule, 2 px rule on hover/focus/error); `boxed` = boxed inputs for future forms (1.5 px ink outline, 4 px radius, `--field-bg-boxed`); `code` (Registration code) = full **stamp box** (1.5 px ink outline, 4 px radius, sunken fill, 2 px 2 px hard print shadow, 16 px CordialDrop prefix, Azeret Mono `mono-md` value) with uppercase **display only** (`text-transform: uppercase` plus `autoCapitalize="characters"`), `autoComplete="off"`, `autoCorrect="off"`, `spellCheck={false}`. Registration codes are case-insensitive; uppercase display is convenience, not a validation rule. |
| `placeholder` | `string` | — | Use only for examples ("username", "e.g. VIMT-7K2Q-9XPD"); hide from accessible name (label already names the field). |
| `helperText` | `string` | — | `caption` muted; hidden while `error` is present (error replaces helper). |
| `error` | `string` | — | Renders error icon + message in danger fg, sets `aria-invalid="true"`, `aria-describedby` points to the error id. |
| `required` | `boolean` | `false` | Adds `aria-required="true"` and a visible "(required)" hint in the label line or helper. |
| `disabled` / `readOnly` | `boolean` | `false` | Disabled uses disabled surface/text; readOnly keeps normal contrast and is focusable/copyable (used for usernames and invite codes). |
| `leadingIcon` | `LucideIcon` | — | Decorative 16/20 px; does not replace label. |
| `trailingAction` | `{ label, icon, onClick, pressed? }` | — | E.g., password reveal, clear search. Rendered as a labelled `IconButton` (36/44 px hit area). |
| `maxLength` | `number` | — | On `TextareaField`, shows `{n} / {maxLength}` when `showCounter` is true (e.g., Bio `0 / 280`). |
| `autoComplete`, `inputMode`, `autoCapitalize`, `spellCheck`, `enterKeyHint` | native-ish | — | Implemented auth autocomplete values: `username`, `current-password`, `new-password`, `nickname` (Display name); Registration code sets `autoComplete="off"`, `autoCapitalize="characters"`, `autoCorrect="off"`, `spellCheck={false}`; Avatar URL sets `autoComplete="url"`, `autoCapitalize="none"`, `autoCorrect="off"`, `spellCheck={false}`. |
| `onBlur` / `onKeyDown` | handlers | — | Parent performs validation on blur and Enter submits form. |

**Cordial Press field anatomy (applies to TextField and TextareaField):**

- **Label row:** optional Azeret Mono `overline` index (`01`, `02`, `03`, `04`; `aria-hidden`) + visible UI `label` (14/20, 600) + `(required)` hint. The index is decorative ordering; the accessible name remains just the label (e.g., "Username").
- **Ruled input:** input text sits directly on the slip/leaf surface (`--field-bg: transparent`); a 1.5 px `--color-border-ink` bottom rule runs the full field width with 8 px gap from the label row and 10–12 px vertical padding so the control reads as a ruled line on a printed form. No rounded box, no inset shadow on standard auth/profile single-line fields.
- **Focus:** 2 px `--color-focus-ring` outline with 2 px offset plus the bottom rule thickening to 2 px `--color-border-focus`; no glow. **Hover** (fine pointers): bottom rule thickens to 2 px (never colour only). **Error:** bottom rule becomes 2 px `--color-danger-fg`, error row below shows CircleAlert icon + error text; helper hidden while error shows. **Disabled:** `surface-3` fill, muted text, border-subtle rule. **Read-only:** keeps full contrast and rule; not focusable. **Read-only code display** (future read-only username/invite field): ruled line with normal text, no input chrome.
- **Code stamp box:** label row + 4 px radius box (background sunken, 1.5 px ink border, 2 px 2 px hard print shadow), 16 px `CordialDrop` at the left prefix followed by an Azeret Mono input. The field grows to 48 px touch height; on focus the outline ring surrounds the whole box and border uses `--color-border-focus`.
- **Textarea slip (Bio):** boxed textarea with `surface-sunken`/leaf surface, 1.5 px ink border, 4 px radius, 3 rows default, 12 px padding; counter `0 / 280` always visible in `caption`/Azeret Mono at the right of the label row or below field meta, tabular; no resize handle in auth/shell, vertical auto-grow optional in future composer contexts.

**States:** default (rule 1.5 px ink), hover (rule 2 px on fine pointers), focus-visible (2 px outline + 2 px offset + 2 px rule in focus colour), filled, reading placeholder (`--color-text-muted`), error (2 px vermilion rule + CircleAlert icon + message, `aria-invalid`), disabled, readOnly, password-revealed (eye/eye-off icon button with `aria-label` + `aria-pressed`, focus visible on its 36/44 px hit area), code-copied/revealed where applicable. On Android the single-line height is 48 px and font is 16 px (`body-lg`); desktop ruled fields are min 40 px input height with `body-md` (password/code follow sizing; code is 48 px on touch).

**Accessibility & behavior**

- Use `useId()` to link `label[for]`, `aria-describedby` (helper or error), and `aria-invalid`. Errors are announced when focus moves to the field on form submit, and form-level alerts use `role="alert"`.
- Password reveal button has `aria-label="Show password"` / `"Hide password"` and `aria-pressed`; after toggling, focus remains on the reveal button and the caret/selection stays usable.
- Do not rely on red border only: error includes icon + text + `aria-invalid`.
- Input fields inside modals/sheets remain keyboard-aware (see BottomSheet).
- `autoFocus` only in desktop dialogs where the input is the primary task (Join community); never auto-focus on Android in a way that hides context behind the soft keyboard without scrolling into view.

---

### 2.4 Textarea and MessageComposer

**Purpose:** `Textarea` is a generic multi-line input (bio, descriptions); `MessageComposer` is the dedicated message-entry bar for text channels.

**Textarea props (implemented as `TextareaField`):** `label`, `value`, `onChange`, `rows` (default 3), `maxLength`, `showCounter` (default `true` when `maxLength` is set — Bio shows the counter continuously, e.g. `0 / 280`, with the character count in Azeret Mono `mono-sm` to the right of the label/meta row), `helperText`, `error`, `disabled`, `readOnly`, `placeholder`; future message composer adds `autoGrow` (max 6 lines). Cordial Press styling: boxed paper well (1.5 px ink outline, 4 px radius, `--field-bg-boxed`, 12 px padding), rule-focused outline + border; states mirror TextField.

**MessageComposer anatomy (Cordial Press index-card slip):** outer slip (`--composer-bg` surface-2, 1.5 px `border-ink`, 6 px radius, `--shadow-print-3` desktop only, 12 px padding; edge-docked with no shadow on mobile) → top line in Azeret Mono `overline`/`mono-sm` (`TO: #general` on the left, character counter/`ENTER = SEND` hint on the right, muted) → auto-growing field (`--composer-field-bg` transparent, 16/24 `body-lg`, no inner box) with placeholder "Message #{channel}" → bottom-right **Send** stamp (rectangular 4 px radius, 1.5 px ink outline, hard `--shadow-print-2`, SendHorizontal 20 px + "Send" text on desktop; icon + label or 44 px stamp on touch; Cordial solid when enabled, neutral `surface-3` with no shadow when empty; 90 ms press). On focus-within the slip outline becomes 2 px and a 16 px Drop appears at the left of the `TO:` line; do not add a glow. No attachment button in v1. A helper/status row (offline, error, counter over 1,800) sits above the slip inside the composer region; validation/offline copy is unchanged.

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
- During slow/failed sends, the composer remains usable for new messages; failures render as failed ledger rows ("Not sent" with Retry/Remove).
- Input is plain text; newlines preserved; HTML is never rendered.

**Accessibility**

- `<form aria-label="Message #{channel}">`; textarea has visible-to-screen-reader label ("Message #{channel}") and `aria-describedby` pointing to shortcut help (visually hidden on desktop: "Press Enter to send, Shift+Enter for a new line") and counter/offline helper when present.
- After send, focus stays in the textarea. After channel switch, focus strategy above.
- Send button's `disabled` reflects validity; its accessible name is "Send message". It does not rely on icon alone for screen readers.
- Live region announcements of send failures are handled by the parent's toast/live region; the composer does not announce every keystroke.

---

### 2.5 Avatar

**Purpose:** visual identity for users: a profile image from `avatar_url` when present and valid, otherwise a generated initials monogram on the tested Cordial identity fill with white initials. No image upload and no color picker in Phase 1.

**Anatomy (Cordial Press):** circular **monogram stamp** (full radius) with centered white initials on `--avatar-bg-cordial` (`#B02042`), or an `<img>` filling the circle when a URL is set and loads. Masthead/profile avatars (40–48 px) get a 1.5 px `--color-border-ink` ring and a hard `--shadow-print-2` offset — the avatar reads as a small stamped seal; compact list/message avatars keep the circle and may omit the shadow to avoid noise. Small presence dots/badges/rings sit on a 2 px cutout using `--color-presence-ring`; future member/voice wrappers add them (Phase 1 shell avatar has none).

**Props (implemented)**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `name` | `string` | **required** | Initials source and fallback label; empty/whitespace becomes `"?"`. |
| `url` | `string \| null` | `null`/omitted | Profile `avatar_url`; trimmed. Non-empty triggers an image attempt; a failed URL falls back to the monogram. |
| `size` | `"md" \| "lg"` | `"md"` | 40 / 48 px implemented (used in shell header / future profile surfaces). The token scale reserves `xs`/`sm`/`xl`/`2xl` for future list/profile/call surfaces. |

Future member/voice surfaces may extend the component with identity fills from `DESIGN_TOKENS.md` §12.3, squircle community shapes, and presence badges; those are not part of the Phase 1 API.

**States:** monogram (no URL; solid Cordial fill with white initials), image loaded (fills the ring; a failed image falls back to monogram), image load error → monogram, URL changed → fresh image attempt, missing name → `"?"`, masthead/profile stamped variant (ink ring + print-2 shadow), compact unstamped variant. The image uses `alt=""`, `referrerPolicy="no-referrer"`, and the component wrapper renders `aria-hidden="true"` because adjacent visible text (display name / `@username` in the shell header) always names the user; standalone/presence uses must add their own accessible name. Do not place the CordialDrop inside the avatar as a face/badge — the avatar's monogram is already its own mark.

**Accessibility**

- Initials: first letter of the first word plus first letter of the last word for multi-word names; for a single word, the first two characters (grapheme-safe); fallback `"?"`; uppercase, clamped to 2 characters.
- White initials, profile image, and monogram are decorative where visible text names the user; do not announce the image twice. An image failure silently falls back — no error UI is shown for a broken avatar image.
- White on `#B02042` measures 6.71:1. The eight identity fills in `DESIGN_TOKENS.md` §12.3 remain approved tokens at ≥ 6.3:1; Phase 1 renders monograms on Cordial only, and there is no swatch picker. Avatar colors never signal presence or error.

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
| `shape` | `"stamp" \| "count"` | `"stamp"` | **Cordial Press:** no pill badges. `stamp` = rectangular 18 px-high tag, `--radius-xs` (2 px), 1.5 px `border-ink`, 1 px 1 px hard `--shadow-print-1`, label in Azeret Mono `overline` (12/16, 600, uppercase, +0.10em), e.g. `OWNER`, `ADMIN`, `MEMBER`, `COMING LATER`; `count` = compact 2 px-radius rectangle (not a circle/pill), tabular numerals, optional border, no shadow inside dense lists. |

**Cordial Press stamp rule:** role/status badges use uppercase short mono text and physical stamp edges; `"You"` may remain a quiet brand-tinted `stamp` (`--badge-bg-brand` + border `--color-brand-border`); destructive/error counts use the danger tonal fill + text, never Cordial red as an error. Counts stay numeric ("2", "99+") and are never replaced by Drops; the Drop is an unread *adjacency* mark, not a number.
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

**Anatomy (Cordial Press notice stamp):** small pasted paper strip (`--toast-bg` surface-2, 1.5 px `border-ink`, 4 px radius, `--shadow-print-4` hard offset, no blur) with tone icon (info/success/error) + UI message + optional action button (ghost/stamp) + optional dismiss Stamp IconButton for errors/actions. Optional short mono overline (`SAVED`, `BACK ONLINE` — visual framing only; the message text stays complete on its own).

**Behavior & states**

- Enter 140 ms fade/slide 4 px (ink stamp settles; reduced motion opacity only); auto-dismiss default 3,000 ms (2,000 ms for call dispositions, 5,000 ms for errors with actions); pause timer while hovered/focused/hovered-within; resume on leave/blur. Dismiss on Esc only when focus is within the toast/region; do not steal focus when appearing. Toasts sit above the call overlay and stack upward; they never use Drop/Cordial red for errors, only the danger tokens.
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
| `color` | avatar color | `cordial` | Fill with white initials; Phase 1/default is Cordial, other tested identity fills are reserve. |
| `index` | `number` | position in list (1-based) | Cordial Press plate number shown as two-digit Azeret Mono `01`, `02` in the plate's top-left corner; `aria-hidden` (the community name is the accessible label). |
| `selected` | `boolean` | `false` | `aria-current="page"` (or `true`); brand left indicator + selected background + primary text + 1.5 px ink border and `--shadow-print-3` stamp. |
| `hasUnread` | `boolean` | `false` | Shows the 8 px **CordialDrop unread marker** at top-right over a 2 px surface cutout; pushes accessible name "…unread messages". No count on the rail (counts stay in channel list). Friends pending requests belong to the Friends rail item, not community plates. |
| `onSelect` | `() => void` | **required** | — |

**Anatomy & states (Cordial Press numbered plate):** 48×48 px rounded-square **plate** (`--radius-lg` 8 px; within 72 px rail; 44×48 px hit target) on `--color-bg-surface-2`: centered white initials monogram, a tiny Azeret Mono `01` top-left corner index, and 1.5 px ink edge on rest/hover. A 4×28 px Cordial indicator bar sits in the rail margin (pseudo-element, not a border); hover shows 4×14 px; unread is an 8 px CordialDrop at top-right. States: default (flat plate, ink text), hover (fine pointers: `surface-3`, `--shadow-print-3`, `--press-lift`, tooltip name), selected (`--color-bg-selected` deep wine-brown dark / pale Cordial tint light, 1.5 px `border-ink`, `--shadow-print-3`, primary text, indicator bar), focus-visible (2 px ring, 2 px offset, visible outside the plate), unread (Drop), joining/loading (spinner overlay/skeleton). The Friends item at the top of the rail is a separate 44–48 px stamp-like button with a user/people glyph and optional pending count stamp — not a community plate. Does not morph to a circle. Roving tabindex is managed by the parent `CommunityRail`: Up/Down moves, Home/End jumps, Enter/Space selects; the rail is one tab stop and arrow keys move focus with ≥ 6 px rail padding so print shadows/focus rings never clip.

**Accessibility:** `<button>` with `aria-label="{name}"` plus unread state ("{name}, unread messages") and `aria-current` when selected; the plate index is `aria-hidden` because it is ordering metadata. Tooltip on hover/focus shows the community name (desktop). The 8 px Drop is never the only unread cue: the accessible name carries "unread messages" and channel counts remain visible. Focus ring inside the rail must not be clipped (2 px offset, rail item padding 8–12 px). 64 px compact rail keeps hit target ≥ 44 px.

---

### 2.15 ChannelListItem

**Purpose:** channel row in the sidebar (desktop/compact) and in the Android Communities tab.

**Props**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `type` | `"text" \| "voice"` | **required** | Leading icon: `Hash` or `Volume2` (20 px). |
| `name` | `string` | **required** | Displayed text, truncates; accessible name includes channel type. |
| `index` | `number` | 1-based position in its channel group | Cordial Press two-digit Azeret Mono index (`01`) in a fixed column before the channel icon; `aria-hidden` (ordering metadata, not part of the accessible name). |
| `selected` | `boolean` | `false` | Selected channel in current community; `aria-current="page"`. |
| `unreadCount` | `number` | `0` | Text channels only; displays a compact rectangular count stamp (cap "99+") when > 0. |
| `hasUnread` | `boolean` | `false` | Text channels with unread but count not shown/available: primary name + 600 weight + 8 px CordialDrop marker. `unreadCount > 0` implies unread styling. |
| `voiceParticipants` | `Array<{id, name, color}>` | `[]` | Voice channels: number = `voiceParticipants.length`. |
| `selfConnected` | `boolean` | `false` | True if local user is connected to this voice channel; adds speaker-accent indicator next to the name + accessible "You are connected". |
| `onSelect` | `() => void` | **required** | Selects/opens channel; never requests mic (joining is a separate CTA). Rows remain selectable offline from cache; actions requiring network live elsewhere. |

**Anatomy (Cordial Press ledger row)**

- **Three-part grid:** `[index 22px] [icon 20px] [name 1fr] [trailing 1px/auto]`, 8–10 px column gaps, 8 px inline padding; row height 36 px desktop / 48 px Android. Index `01`, `02` in Azeret Mono `mono-sm` 12/16, 450, `--color-text-muted`; icon `#`/`Volume2` 18–20 px in secondary text; name UI `body-md` 14/22 (weight 400 default, 600 unread/selected). Radius 4 px (`--radius-sm`), inset 8 px from sidebar edges. Rows are separated by whitespace, not individual borders.
- **Text:** unread adds the 8 px CordialDrop marker before the name or at the trailing edge and a rectangular count stamp (`caption` 12/16 600 tabular, `radius-xs`, border optional) at the right; unread name = primary + 600. Selected row = `--color-bg-selected` + inset 2 px Cordial edge marker (pseudo-element) + primary name; the mono index remains secondary/muted, the icon stays neutral. Hover = `--color-bg-hover` + 1.5 px underline rule, no shadow/lift (rows are not stamps).
- **Voice:** rows share the same numbering. When occupied, trailing indicator = up to 2 overlapping 18 px outlined initials avatars + Azeret count text (e.g., `2`); when empty, nothing extra. `selfConnected` adds a 2 px honey left edge mark + small `AudioLines` honey glyph beside the name and the accessible "You are connected"; never colour alone. On selection the content view shows the voice slabs.
- **Group headings:** Azeret Mono `overline` (`TEXT CHANNELS · 01–03`, `VOICE CHANNELS · 04+`) in muted text above a 1.5 px **measure rule** (16 px Cordial segment at left + ink rule across); 12 px top margin, 4 px bottom margin. No chevrons/dropdowns are required in v1; groups stay open.

**States:** default, hover (fine pointers only), focus-visible, selected, unread, unread + selected, voice empty, voice occupied, voice selected, self-connected, reconnecting/joining (participant count + live updates never change row height). Selected + unread keeps the count/Drop visible. Voice channels never show unread counts; unread names are not italicized. Live participant changes update the number without layout shift. The Drop is always paired with an accessible "unread messages" phrase and, where a count exists, a numeric badge.

**Accessibility:** `<button>` with `aria-current` when selected. Accessible name examples: "general, text channel, 3 unread messages" / "Lounge, voice channel, 2 people connected, You are connected"; the two-digit index is `aria-hidden` and not read. Icon `aria-hidden`; unread count text includes "unread messages". Parent channel list implements roving tabindex (Up/Down between rows, Home/End) and group headings (`h2`/`h3` with overline style). Touch targets 48 px; long names truncate with ellipsis, full name in tooltip (desktop) and accessible name. Focus ring 2 px with 2 px offset over the selected tint; rows do not use print shadows, so rings are never clipped by offset shadows.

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

**Anatomy (Cordial Press ledger margin):** flat row (min 48 px, touch 56 px) directly on the pane/margin surface with a 1 px `--color-border-subtle` divider below — no rounded card, no shadow. Avatar 32–40 px monogram stamp (outlined circle; optional tiny presence cutout badge); identity button with display name (UI 14/20 600, no coloured names) + role **stamp badge** (`OWNER` in Cordial-tinted stamp, `ADMIN`/`MEMBER` neutral ink stamps, Azeret Mono overline 12/600, `radius-xs`, 1.5 px border, 1 px hard shadow; Member only in settings) + `(You)` suffix; second line `@username` / presence in UI `caption` + mono counts where relevant. Optional trailing overflow is a 32/44 px stamp `IconButton`; menu items separated. Does not wrap interactive buttons inside a row button: identity area is a button, overflow is its sibling. Group overlines (`OWNER`, `ADMINS`, `MEMBERS` or `ONLINE — 3`) use Azeret Mono overline + measure rule; no card wrappers.

**States:** online/offline/in-voice/in-call/unknown; self; role owner/admin/member; menu open; action pending (row shows busy state in dialog, not a spinner in the name); offline stale presence ("Presence unavailable while offline"). In settings, a member being kicked shows loading on the confirm dialog and is removed live on success.

**Accessibility:** Identity button accessible name includes display name, `@username`, role if shown, "(You)" if self, and presence label. Role badge text is read (e.g., "Owner"); role colour is supplementary. Overflow label context-specific ("Actions for @username"). Keyboard Enter on identity opens profile; menu key/activation via standard Button/DropdownMenu. Presence icons have text equivalents; colour never alone. In member lists, group headings (Owner, Admins, Members / Online, Offline) organize rows in `h3`/overlines.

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

- **Cordial Press ledger row — no bubbles.** Every message is a flat row on the content surface (no rounded bubble, no card, no tinted container, no tail): `[56 px timestamp margin (desktop)] [40 px avatar stamp column] [body column]`. Body text is plain UI `body-lg` 16/24 in primary text, max 2000 chars, aligned to one column from first line to last. On mobile the margin collapses; a mono timestamp sits at the row's top-right or inline in the author line.
- **Ungrouped (first of group):** row top padding 12 px; margin shows `10:02` in Azeret Mono `mono-sm` 12/16 muted, tabular; avatar is a 40 px circular monogram stamp on Cordial fill (or profile image) with 1.5 px ink ring; author line = display name in UI `label-md` 14/20 600 primary + optional role stamp badge (`OWNER`/`ADMIN`, Azeret overline) + no coloured usernames; no timestamp repeated in the header on desktop (margin holds it; mobile header includes the mono time). Body follows after 2 px gap.
- **Grouped:** same author within 7 minutes and no divider/tombstone between: no avatar, no author name, no role badge; body stays aligned to the same body column; margin normally empty, showing a muted `mono-sm` timestamp on hover/focus-within (desktop) and always available in the accessible label. Top padding 2 px.
- **Own messages:** same left-aligned ledger row; no bubble/right-alignment/"You" label required (monogram/name identify). No accent tint for own messages.
- **Edited:** `(edited)` in muted UI `caption` (or mono-sm) immediately after body; accessible description includes "edited at {full time}". Never the only indication missing time info.
- **Tombstone:** preserves row slot and list structure; renders a struck ledger line — 1 px `--color-border-subtle` rule passing through a muted row with Trash2 16 px + "This message was deleted." in italic UI 16/24 muted, no avatar/author/actions, no hover/focus copy or delete. Accessible name "Message deleted". Content is removed from client state and DOM; no residual hidden text. Tombstones never get a Drop or Cordial/vermilion accent.
- **Sending:** body remains readable at full primary text; row end shows a small Clock/LoaderCircle 16 px + "Sending…" in muted `mono-sm`/caption, `aria-label="Sending"`. No bubble pulse.
- **Failed:** row gets a flat low-coverage tonal wash (`--color-danger-bg-subtle`) and a 2 px vermilion edge marker at the *left margin edge only if* paired with CircleAlert/TriangleAlert + "Not sent" text — never a coloured left-border card. End-of-row status includes TriangleAlert 16 px, "Not sent", **Retry** and **Remove** ghost/stamp buttons (`size="sm"`, 32 px desktop, ≥44 px touch); on mobile buttons wrap below the body. Failure is conveyed by icon + text + actions, not hue alone. Retry re-submits with idempotency key; Remove discards the local failed row.
- **Hover/focus actions (desktop):** no bubble chrome; on pointer hover and `:focus-within` (not hover-only) a **stamp action bar** appears in the row's top-right corner: square 28 px stamp IconButtons (`radius-sm`, 1.5 px ink outline, hard 1 px print shadow, 90 ms press) — **Copy text** (Copy) and **More actions** (MoreHorizontal; opens DropdownMenu with View profile, Delete message if own). The More button is always reachable by Tab; when focus enters a row the action bar stays visible. The row gets `--message-hover-bg` flat wash + a 2 px Cordial rule at the extreme left margin (optional, never rounded).
- **Android:** a visible 44 px **More actions** stamp/ghost IconButton at the row top-right (muted, ≥44 px) plus long-press (500 ms, cancelled on movement > 10 px or scroll) opening the action BottomSheet: View profile, Copy text, Delete message (if own, vermilion tone with icon). Long-press is never the only path; the More button is the keyboard/switch/TalkBack path. Action sheet rows are 48 px with hairline dividers.
- **New messages while scrolled up:** handled by MessageList, not MessageItem; a floating rectangular "New messages" button (6 px radius, secondary stamp: 1.5 px ink outline + hard print shadow-3, ArrowDown 16 px + UI 14/600 label) sits 12 px above the composer slip inside the content pane. No pill. Activating scrolls to newest, clears the pill, and announces "Jumped to newest messages" if needed.
- **Date/new dividers (MessageList):** date divider uses a 1 px rule with Azeret Mono `mono-sm` uppercase label (`21 DEC 2026` / `TODAY`); new/unread divider uses a 16 px Drop at the rule start + `NEW` mono overline in Cordial drop colour and a 1 px rule. No rounded divider chips required.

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

**Anatomy (Cordial Press ledger rule):** a 1 px `--date-divider-line` horizontal rule with a small centered/left **Azeret Mono `mono-sm` 12/16, 500, uppercase** label (`TODAY`, `YESTERDAY`, `21 DEC 2026`) in muted text — no rounded chip or surface needed; the label sits on the content surface with 8 px horizontal breathing room. First message of day uses a full date; current year can omit the year in visible text while the accessible label always carries the full date. Optional 3 px wide × 8 px tall Cordial tick marks at rule ends are allowed once per divider, purely decorative.

**Behavior & states:** static, non-interactive, not focusable, never sticky (the content header is the only sticky header in the channel). Semantics: `<div role="separator" aria-label="Messages from {full date}">` containing visible `<time datetime="…">`; if using a heading-style group label, use `role="heading" aria-level="3"` with the full date text. Screen readers receive the full date, not only `TODAY`. Localized date formatting comes from component logic (no hard-coded month names); uppercase is via CSS `text-transform`. Reduced motion irrelevant. The related **New divider** is a separate MessageList element: a 16 px `CordialDrop` at the rule's left end, `NEW` in Azeret Mono overline with `--color-drop`, followed by a 1 px `--color-drop` rule and the unread text/count accessible label ("New messages"). Not dismissible; disappears once read per existing unread rules.

---

### 2.19 TypingIndicator

**Purpose:** ambient indication that other users are composing in the current text channel.

**Props:** `users: Array<{ id, displayName }>`; `maxVisible` (default 2). Parent debounces: show only after 300 ms of first typing, hide 5 seconds after last signal or when channel changes; exclude self; ignore stale events.

**Anatomy (Cordial Press):** reserved single line above the composer slip (height 24 px, does not shift layout): **three 4 px `CordialDrop` marks** in `--color-drop` (or a compact three-tick Measure variant for dense layouts — choose one per surface) followed by UI `caption` 12/16 text in `--color-text-muted`:
- 1 user: "Alex is typing…"
- 2 users: "Alex and Sam are typing…"
- 3+ (with maxVisible 2): "Several people are typing…"

All three marks share one `CordialDrop` path scaled to `--motif-typing-drop` (4 px), 3 px gap, staggered opacity 0.35 → 1 over 800 ms, 140 ms stagger. They are decorative (`aria-hidden`), not Drops that carry unread/invite meaning.

**States:** hidden (empty users), visible with 1/2/many; opacity stagger runs only while active. Under reduced motion all three marks render static at 45% opacity (no bounce/loop); text remains. Not shown for self. Typing line uses no shadow, border or backdrop.

**Accessibility:** The visual line is supplementary; use a separate visually hidden `aria-live="polite"` region that announces typing state only when it transitions from hidden to visible (not on every animation tick, not on each keystroke). Do not re-announce every few seconds while the same users remain typing; reset when hidden. Avoid placing this live region inside the message log. The three Drops are `aria-hidden`; the text carries the complete state.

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

**Desktop anatomy — Cordial Press ON AIR transmission strip (64 px tall; `--voice-bar-bg` surface-2, 1.5 px `border-ink` top rule only, 0 radius, no shadow — a docked strip, not a floating card):** left block is a button opening the voice channel view: `[ON AIR zone: 8×8 px honey square tally + Azeret Mono overline "ON AIR" in honey]` followed by `[channel name in Fraunces headline 22/28, primary]` and a mono count ("3 connected · Lounge") / status line ("Voice connected · 3 connected" or "Reconnecting voice…" with spinner) in secondary UI text; a small ChevronUp/right affordance sits at the far right of the block. When reconnecting, tally becomes an outlined honey square + spinner and status reads "Reconnecting voice…". Right controls: Mute toggle (quiet ghost/stamp IconButton, neutral surface; Mic/MicOff; label "Mute microphone", `aria-pressed`; muted state uses neutral pressed surface + icon swap + visible/screen-reader status "You are muted", never vermilion), Deafen toggle (Headphones/HeadphoneOff; label "Deafen", `aria-pressed`; neutral), visible **Disconnect** stamp (`danger-outline` tonal vermilion: danger-fg PhoneOff icon + label on danger-bg-subtle with 1.5 px danger-fg outline + `--shadow-print-2`, 4 px radius, `sm`/`md`; accessible name "Disconnect from {channel}") with 90 ms press on fine pointers. Hover tooltips include shortcut "Ctrl+Shift+M" on mute; tooltips are mono short hints + UI explanation. Status changes announce via live region ("Connected to Lounge", "You are muted", "Reconnecting voice…"). While `reconnecting`, Mute/Deafen are disabled with tooltip "Reconnecting voice…", Disconnect remains active, tally outlined; audio paused. While deafened, the mic button shows muted and is disabled with explanation "Undeafen to change your microphone." (UX F-07). No Drop appears in the strip; the honey Measure ticks appear on participant slabs/call overlay, not as decoration here.

**Android `VoiceMiniBar` props:** `channelName`, `participantCount`, `connectionState`, `muted`, `deafened`, `onExpand` (opens BottomSheet), `onToggleMute`, `onToggleDeafen`, `onDisconnect`. Anatomy — Cordial Press ON AIR strip (56 px + bottom safe-area handling; `surface-2` bar with 1.5 px `border-ink` top rule and `--shadow-print-3` only when docked; docked above tab bar on root tabs, at bottom edge on pushed screens): left expand button (~flex 1, ≥ 44 px high) with an 8 px honey square tally + tiny Azeret Mono `ON AIR` overline (honey) above/left of one-line channel name in UI `label-md` 600 (truncate) + mono count in Azeret `mono-sm`; trailing 44×44 icon buttons for Mute, Deafen, Disconnect (Disconnect = `danger-ghost` square with PhoneOff + accessible name "Disconnect from {channel}"; neutral fill/icons for Mute/Deafen with icon swap and pressed state). Whole bar slides up 180 ms decelerate (reduced motion: instant/opacity). Icon states mirror desktop (pressed, icon swap, disabled while reconnecting except Disconnect). Under reduced motion no pulsing/slide. Tapping the left region or swiping up opens the expanded sheet; icon buttons do not trigger expansion.

**Expanded voice sheet (composition, Android):** BottomSheet (`surface-1`, 1.5 px ink outline, 10 px top radius, 5 px hard print shadow) with overline `ON AIR` + 8 px honey tally, title "{channelName}" in Fraunces `headline` 22/28 + "Voice connected" status (or "Reconnecting voice…") in UI `body-md` secondary, participant rows/slabs (wrap/grid) each with a 5-tick honey `CordialMeasure` while speaking, large controls row: **Mute** (neutral stamp toggle, label + icon), **Deafen** (neutral stamp toggle, label + icon), **Disconnect** (tonal `danger-outline` stamp: vermilion PhoneOff icon + label on `danger-bg-subtle` with 1.5 px `danger-fg` outline + hard print shadow; radius 4 px, ≥ 48 px height); secondary underlined text button "View channel" closes the sheet and navigates to the voice channel view. Closing sheet never disconnects. Buttons ≥ 48 px; labels always visible in the sheet (not icon-only). Focus/accessibility per BottomSheet; live region announcements as on desktop.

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

**Anatomy (Cordial Press slab):** flat slab on `surface-2`, 1.5 px `border-subtle` outline, `radius-md` (6 px), no blur; centered circular avatar monogram (Cordial fill/profile image, 64–72 px for md) with a 2 px `--color-presence-speaking` ring when speaking and a 5-tick **CordialMeasure** in honey directly beneath/beside the name while speaking (idle ticks stay hidden or rendered in `--color-border-subtle`; when nobody speaks no tick animates). Name uses UI `label-md`/`heading-sm` 600 primary (not Fraunces), optional "You" **stamp badge** (neutral, `radius-xs`, 1.5 px outline, 1 px shadow, Azeret overline), status line in UI `caption`/`body-sm` secondary with neutral MicOff/HeadphoneOff icons and visible labels ("Muted", "Deafened") where space allows. Mute/deafen icons use `--color-text-secondary` — never vermilion or Cordial — because being muted is a normal state, not an error or an action. In `sm` row: 40 px avatar + name + neutral icons + "You" inline; tick meter at 16 px height. Never colour the Measure with the Cordial red; it is honey only, and never place the Drop on a tile.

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

1. **Incoming (`incoming`, voice or video):** full-viewport stage (`--color-stage-bg` `#11100D` in both themes); centered `--call-card-bg` column (opaque `#27211B` fallback, 1.5 px `--color-border-ink` outline, `radius-xl` 10 px on desktop, `--shadow-print-5` hard offset; full-bleed on Android) with an Azeret Mono overline `INCOMING CALL` + 8 px honey square tally at the top, 112 px circular avatar stamp with 1.5 px ink ring + 2 px hard print shadow, display name in Fraunces `headline` 22/28 (stage text `#F4EEE3`), `@username` in Azeret Mono `mono-sm` (`--color-stage-text-secondary`), label "Incoming voice call" or "Incoming video call" in UI `body-md`, and two large stamp buttons: **Decline** = tonal `danger-outline` stamp (vermilion PhoneOff + label on `danger-bg-subtle` with 1.5 px `danger-fg` outline + hard print shadow) and **Accept** = Cordial `primary` stamp (Phone/Video + label). Buttons sit side-by-side with ≥48 px height and flex:1 on both platforms; at ≤320 px keep side-by-side if each remains ≥ 120 px, otherwise stack Accept above Decline full-width at 48 px. No Close X, no scrim-click dismiss, Esc/Back ignored. Initial focus on the heading container (`tabindex=-1`); Tab goes to Decline then Accept. Slow 2 s avatar breathing ring uses `--color-presence-speaking`; static ring under reduced motion.
2. **Outgoing (`outgoing`):** same stage/card, copy "Calling {display name}…" / "Ringing…" with a small progress indicator; single **Cancel** = `secondary` button (neutral, PhoneOff icon; not tonal vermilion because canceling before answer is not destructive). Esc/Back or focused Cancel cancels. Initial focus on the heading container (avoids accidental Enter-cancel); Tab reaches Cancel. Live region announces "Calling {name}" then "Ringing".
3. **Connecting (`connecting`, after accept/connecting media):** stage with peer avatar/name and "Connecting…" + subtle spinner; single **End call** button (tonal `danger-outline` while media is not yet active) available. No mute/camera controls until media is ready.
4. **Active voice call:** centered opaque card (max 560 px desktop; full-bleed on Android; `--call-card-bg`, 1.5 px ink outline, `radius-xl` 10 px, `--shadow-print-5` hard offset) with an Azeret Mono honey `ON AIR` overline + 8 px square tally, large remote avatar (112–160 px) with speaking ring, remote name in Fraunces `headline` 22/28, "Connected" + duration timer (Azeret Mono `mono-sm` tabular), **CordialMeasure** honey speaking ticks beneath the name (static under reduced motion), status line "You are muted" in stage secondary text when muted, and bottom control cluster: **Mute microphone** toggle (52–56 px neutral circular control on stage: `#27211B` bg + hairline; Mic/MicOff icon, `aria-pressed`; when muted uses neutral `surface-3` background + MicOff slash + visible status text "You are muted", never vermilion) and **End call** (solid vermilion `--call-end-bg` `#A8321D`, 52–60 px, 4 px stamp radius with 1.5 px ink outline or circle only inside this overlay cluster, PhoneOff icon + explicit "End call" label, white text 6.69:1, hard 2 px print shadow, 90 ms press). Camera control absent. No local self tile. Esc/Back ignored. If remote mutes, show MicOff + "Muted" near the remote name. Local mute toggles announce "You are muted"/"Microphone on".
5. **Active video call:** remote video (`object-fit: cover`) fills the viewport over the dark stage (`--color-stage-bg` `#11100D` letterbox in both themes). Remote camera off shows peer avatar + "{Name}'s camera is off" on `#27211B` with stage text. Header and bottom controls sit on the functional neutral ink scrim `--color-stage-scrim` (black-to-transparent, never colored or brand-decorative), padded for safe areas. Header: Azeret Mono honey `ON AIR` overline + 8 px square tally, remote name in Fraunces `headline` 22/28, "Connected · 02:14" in `mono-sm` tabular, optional neutral stamp status "You are muted"; a compact `CordialMeasure` honey meter may sit beside the name while the remote speaks (static under reduced motion). Local self-view PiP: 120×160 px desktop top-right / 96×128 px Android, mirrored, 2 px light border, `radius-lg` (8 px), `aria-hidden` (decorative; camera control conveys state); when camera is off, show a "Camera off" placeholder in stage secondary text. Bottom control cluster: Mute toggle, Camera toggle, End call (solid vermilion `#A8321D`, larger 60 px, PhoneOff + "End call"). Mute/Camera controls are neutral stage circles (52–56 px) with icon swap + `aria-pressed` + short visible labels beneath icons on Android; desktop shows tooltips. On narrow landscape Android (<480 px height guard), reduce padding but keep controls ≥ 44 px and visible.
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

**Anatomy (Cordial Press stamp field):** overline `INVITE CODE` in Azeret Mono + visible label row; copy field row = read-only **stamp box** (`surface-sunken`/`--invite-code-bg`, 1.5 px `border-ink`, 4 px radius, 2 px 2 px hard print shadow, 48 px height, selectable code in Azeret Mono `mono-md` 14/20 500, +0.06em, grouped by hyphens) + trailing **Copy** stamp `IconButton` (1.5 px ink outline, hard 2 px shadow, 90 ms press; label "Copy invite code", 44–48 px hit target; icon swaps Copy → Check for 2 s, border briefly success-fg or background success-bg-subtle) + helper text; optional **Rotate code** tonal vermilion stamp (`danger-outline`, RotateCw icon + label) with caption "Rotating invalidates the current code immediately." Copy success: live region "Invite code copied."; failure: toast + live region error; code stays selectable. No Drop prefix is required here (community invite code is not the registration invite); the stamp-box language carries identity.

**States:** loaded, copied (2 s), copying (aria-busy briefly/disabled?), offline (Copy works offline since code is local; Rotate disabled), loading skeleton, load error, copy error, rotated (parent passes new code; announce "New invite code: {code}? Do not read full code aloud by default"—announce "Invite code rotated. The old code no longer works." and focus moves to code field with group label "Community invite code, rotated"). Long codes wrap at group separators within the field up to 2 lines (min-height 48 px grows); Copy remains aligned. Dark/light contrast: code text primary on sunken = 16.6+/15.4+; border strong ≥3.25:1.

**Accessibility:** group is `<section aria-labelledby>` or fieldset-like with visible label; code is `<code>` or read-only `<output>` with `aria-label="Community invite code {spaced groups for screen readers?}"`. Screen readers may read hyphenated codes awkwardly; provide a visually hidden readable grouping (e.g., group-by-group with spaces) while visible shows hyphens. Copy button's accessible name stays "Copy invite code"; success announced via live region "Invite code copied." Rotation confirmation is a destructive Modal owned by the parent; **Rotate code** button is reachable via Tab and marked `aria-haspopup="dialog"`. Offline state does not block Copy.

---

### 2.26 EmptyState

**Purpose:** explain an empty, neutral surface and offer the next step.

**Props (Cordial Press):** `folio?: string` (optional ambient mono label, e.g., `PLATE 01`, `FIRST PAGE`, `NO ONE YET`), `title: string`, `body: string`, `primaryAction?: { label, onClick, iconLeft? }`, `secondaryAction?: { label, onClick }`, `size?: "page" | "section" | "inline"` (page = large printed empty plate with `CordialSeal`; section = medium seal or icon; inline = compact for sheets/drawers), `headingLevel?: 2 | 3 | 4` (default 2), `icon?: LucideIcon` (only for `section`/`inline` compact variants; page states use the seal, not an arbitrary icon).

**Anatomy:** centered column (max-width 420 px / body 40ch) directly on the pane/canvas — **no floating rounded card and no old icon-in-a-circle disc**. `size="page"`: `CordialSeal` (`--motif-seal-md` 64 px default, `lg` 88 px on tall page states: Drop at 36% centered + CordialMeasure honey ticks below inside a 1.5 px ink ring + inner rule) → optional folio line in Azeret Mono `overline` muted with a 16 px `CordialDrop` lead (`PLATE 01`) → title in **Fraunces `display-sm`** (28/34, 600, `WONK 1`, `SOFT 60`, primary text) → body (`body-md`, secondary, centered) → actions row: primary Cordial **stamp** Button (4 px radius, 1.5 px ink outline, hard print shadow, 90 ms press) + optional secondary underlined ghost/link button; stacked full-width 48 px on Android, side-by-side on desktop. `size="section"`: seal `sm`/small Drop or a 20 px Lucide icon in muted text, title UI `heading-md` 18/26 600. `size="inline"`: 16 px Lucide icon/Drop + UI `heading-sm`/`body-md`, left aligned in sheets/drawers. Page variant sits on a clean or very faint ledger-grid field (never behind body copy), vertically centered with 80 px top offset on tall desktop, Android top padding ~48 px; scrolls on short viewports. Copy is unchanged from UX_SPEC §6.3.

**States:** default; loading is not applicable. Offline variants use the same component with only actions valid offline (the parent renders a disabled/hidden action with an explanatory helper rather than a clickable dead button). Empty states are informational, never errors — failures use `ErrorState`.

**Accessibility:** title is a real heading at the configured level (`h2` default) inside `<section aria-labelledby>`; body text is normal text; `CordialSeal`/folio glyphs/icons are decorative (`aria-hidden="true"`) and the folio is not the accessible title; actions are real Buttons. Do not auto-focus the empty state on load; focus remains on channel navigation/content heading. On mobile, actions min-height 48 px with 8 px gap. Copy is normative from UX_SPEC §6.3; decorative folios never replace it. On call/voice empty states, `Join voice` stays `primary` stamp; on no-community states `Join with code` stays primary.

---

### 2.27 ErrorState

**Purpose:** communicate a failed load/action with a recovery path, inline within a pane or full-screen for blocking startup errors.

**Props:** `title: string`, `body?: string`, `onRetry?: () => void`, `retryLabel?: string` (default "Try again"), `tone?: "error" | "neutral"` (neutral for offline/no-cache states; error for failures), `variant?: "panel" | "full" | "inline"`, `icon?: LucideIcon` (default TriangleAlert for error, WifiOff for offline tone), `headingLevel?: 2 | 3`, `children?` for extra actions.

**Anatomy (Cordial Press):** `panel`/`full` — a printed **error slip** directly on the pane/canvas: surface-1/surface-2 fill, 1.5 px `--color-danger-fg` outline (error) or `--color-border-ink` quiet rule (neutral offline), 4 px radius, optional 2 px 2 px hard print shadow, 20–24 px padding; top overline in Azeret Mono `overline` (`ERROR` in danger-fg, or `OFFLINE` muted) with TriangleAlert/WifiOff 16 px; title in UI `heading-md` 18/26 600 (or Fraunces `headline` only for full-page, never both); body UI `body-md` secondary; actions: **Try again** stamp Button (secondary/primary by context) with RotateCw icon + optional ghost secondary; no icon-in-a-circle disc and never the Cordial Drop. Inline: a single-line tonal strip (danger-bg-subtle, optional 1.5 px danger-fg outline, 2 px radius, no shadow or rounded card) with TriangleAlert + message + underlined text button retry, wrapping on narrow widths. Full-page variant constrains width 420 px, centers vertically, and respects safe areas.

**States:** default, retrying (button loading label "Trying again…" and disabled, `aria-busy`), offline tone (uses WifiOff; retry enabled when online connectivity is possible/manual refresh; explanatory body). When shown after an action error, the underlying surface remains (do not replace the whole screen for a failed send/delete); full variant only for screen-level load failures.

**Accessibility:** container `role="alert"` when an error appears dynamically in place (inline/panel) so it is announced; full-page initial load errors use `role="alert"` as well when result of an action, or a labelled region (`aria-labelledby` title) when present on first paint. Heading level fits document outline. Retry is a real Button with focus visible. Error text uses icon + danger fg + body copy (never color alone). Timing/requests: clicking Retry disables duplicate presses until settled.

---

### 2.28 ConnectionBanner

**Purpose:** persistent, non-blocking status strip for offline and reconnecting states.

**Props:** `state: "offline" | "reconnecting"`, `onRetry?: () => void`, `message?: string` override (defaults below), `cachedContent?: boolean` (when false, body may show no-cache variant via parent ErrorState).

**Normative copy**

- Offline: **"You're offline — messages will be available when you reconnect."** with WifiOff icon and optional **Retry** button (shown when `onRetry` provided).
- Reconnecting: **"Reconnecting…"** with a small spinner/progress glyph; no Retry button.

**Anatomy & states:** full-width strip in document flow at the top of the content area — desktop/compact directly below the 56 px content header; Android at the top of the screen below the safe-area inset and above the app bar. Content pushes down rather than being overlaid. Flat `--color-warning-bg-subtle` honey **notice strip** in document flow (no gradient, no shadow, no card), `--color-warning-fg` text/icon, `WifiOff`/LoaderCircle 16 px + copy, 1.5 px bottom `--color-warning-fg` rule (per `--banner-border`); optional tongued overline `OFFLINE`/`RECONNECTING` in Azeret Mono `overline` before the message on desktop; min-height 40 px desktop, auto height for up to 2 lines on Android; padding 16 px desktop / 12 px mobile. Retry is a compact secondary/ghost button (min 44 px on touch) labelled "Retry". Reconnecting uses the same surface with a neutral progress glyph (static under reduced motion) and `aria-busy="true"`/status. The banner persists until the state resolves and has no dismiss button. When online returns, the banner unmounts and the parent shows a "Back online." toast (3 s).

**Accessibility:** `role="status"` with `aria-live="polite"` and `aria-atomic="true"` for state transitions; never steal focus when it appears. Retry is next in DOM order after banner text and before content controls. If the offline state also disables the composer, the composer keeps its own helper text via `aria-describedby`. Measured contrast: warning fg on warning subtle is 9.07:1 dark / 5.64:1 light; the focus ring on the subtle surface is 13.14:1 dark (paper ring) / 7.46:1 light (Cordial ring).

**Behavior notes:** the dark/light warning surfaces are warm honey; the WifiOff icon + text carry the meaning so color is never the only signal. On Android the banner shifts the mini-bar/tab bar only through document flow and never overlays controls. Do not animate height; a single 140 ms fade/slide-in is allowed (instant under reduced motion).

---

### 2.29 Signature primitives — Wordmark, Drop, Measure, Seal

Full SVG paths and usage rules live in `BRAND.md` §3; token names/sizes live in `DESIGN_TOKENS.md` §3.3 and §10.1. These are primitives used by other components, not interchangeable icon-pack glyphs.

**`Wordmark` (Brand)**

| Prop | Type | Default | Notes |
|---|---|---|---|
| `size` | `"sm" \| "md" \| "lg"` | `"md"` | 22–24 px masthead mobile, 26–28 px desktop header, 36–40 px Splash/auth poster (`--wordmark-size`). Never under 20 px (tittle minimum). |
| `tone` | `"auto" \| "single"` | `"auto"` | `auto` = `--color-text-primary` letters + `--color-drop` tittle; `single` = one currentColor for app icon/print. |
| `as` | heading level / span | `div` | App masthead uses `h1` (as in Phase 1) with accessible name "Vimto"; auth poster uses a non-heading lockup while the page `h1` is the slip heading or poster tagline per screen. Never render two `h1`s on one screen. |

- **Anatomy:** text node `Vımto` (dotless `ı`, U+0131) in Fraunces 600 with wordmark axes, one absolutely positioned `CordialDrop` as the tittle (`.wordmark__tittle`, `0.17em`, `left: 50%`, `top: 0.01em`, `--color-drop`). No tagline, ring, underline, or icon to the left of the wordmark; the Drop already lives in the word. Accessible name is exactly "Vimto"; all inner SVGs and the dotless glyph wrapper are `aria-hidden`.
- **Fallback:** if `ı` is unavailable, normal `i` with the tittle covering the font dot. Do not use an all-caps "VIMTO" wordmark; poster colophons may set the name in Azeret Mono uppercase as an overline only.
- **Do not:** recolor the tittle in danger/success/honey, stretch, outline, add a glow, put the wordmark inside a pill, or replace it with a chat-bubble glyph.

**`CordialDrop`** — props: `size` (token or px; defaults `var(--motif-drop-md)`), `className`, `title?` (only if standalone and not decorative; normally `aria-hidden="true"`). Uses the exact 24×24 path in `BRAND.md` §3.1, filled `currentColor` (caller sets `color: var(--color-drop)` unless on fixed light/dark paper). Never outlined/rotated/filled with a gradient. At sizes below 12 px use a simplified hint-free render (same path, no shadow), never an emoji or Lucide droplet. Permitted contexts: Wordmark tittle; 8 px unread marker (ChannelListItem/CommunityRailItem); `NEW`/typing; registration-code prefix; `CordialSeal`; folio lead; poster watermark. Not permitted: presence dot, avatar face, bullet in text, error, button icon, rating.

**`CordialMeasure`** — props: `level?: 0..5` (voice/speaking tick fill), `animated?: boolean`, `label?: string` (visually hidden state, e.g. "Speaking" / "Voice activity"; decorative when adjacent text already says it), `tone?: "honey" \| "muted"`. Renders 5 rounded ticks 2 px wide with 3 px gaps and heights 6/10/14/10/6 px via SVG viewBox 0 0 22 16 or CSS spans. Idle ticks use `--color-border-strong`; active ticks use honey `--color-presence-voice`. Levels fill from the centre outward (1 → centre tick 3; 2–3 → ticks 2–4; 4–5 → all). Under reduced motion no animation: a static 3-tick active pattern for speaking, static level for meters. Only context that may show live voice level (`aria-hidden` ticks + static "Speaking" label) is `VoiceParticipantTile`/voice bars/call overlay; typing uses 3 static-shape Drops; Splash animates the 5 ticks as a loader. Never use for ratings, progress/percentages, network signal, or decorative section flourishes.

**`CordialSeal`** — props: `size?: "sm" \| "md" \| "lg"` (40/64/88 px), `withTicks?: boolean` (default true for md/lg, false sm), `className`; purely decorative (`role="img"` only if standalone without nearby heading, with `aria-label="Vimto seal"`; normally `aria-hidden`). Anatomy: circle on `--color-bg-surface-2`, 1.5 px `--color-border-ink` ring, 1 px inner rule at 4 px inset, centred `CordialDrop` at 36% diameter in `--color-drop`, honey `CordialMeasure` (22×16) below Drop at 14–16 px, hard offset print shadow sized by seal (`--shadow-print-2` sm, `--shadow-print-4` md, `--shadow-print-5` lg; reduce to `--shadow-print-2` if a dense sheet cannot give the shadow room). Used in Splash (md), page empty states (md/lg), optional auth poster watermark (outline-only variant at large size). Never a button, never inside a message row, never stacked inside another card.

**`Folio`** — Azeret Mono `overline`/`mono-sm` muted line with optional 16 px Drop lead, e.g. `PLATE 01`, `INVITATION No. 01`. Ambient/ordering only; never the only heading, never fake data or fake timestamps. `aria-hidden` when redundant with adjacent title.

---

### 2.30 Auth composition — Poster + Invitation slip (Phase 1 restyle contract)

This composition replaces the centered `.auth-card`-only presentation in `AuthScreen`, `LoginForm`, and `RegisterForm`; **all existing form behavior, field names, autocomplete, validation, focus rules, notices and copy stay unchanged.** Only layout, visual tokens and element wrappers change. Tokens: `DESIGN_TOKENS.md` §12.9, §12.1–§12.2, §12.3; paths in `BRAND.md` §3.

**Desktop (≥1024 px; target 1280×800+, supported 1024×600+)**

- **Stage:** `--color-bg-canvas`, no outer card; a centered auth paste-up `max-width: var(--layout-auth-poster-max-w)` (1180 px), min-height `var(--layout-auth-poster-min-h)` (620 px), grid `minmax(0, 1.2fr) minmax(400px, 432px)`, align center, padding `clamp(24px, 5vw, 64px)`; page may scroll on short windows.
- **Left poster leaf:** `--poster-bg` with the deterministic measure grid (horizontal hairlines every `--pattern-ledger-step` 32 px at 6% + one 1 px vertical Cordial margin rule at `--pattern-margin-offset` from the text edge, `aria-hidden` CSS background; suppressed under forced-colors/high-contrast). Top-left: `Wordmark` 36–40 px with a 12 px Drop tittle; optional tiny overline `CORDIAL PRESS · PRIVATE CELLAR` in muted Azeret Mono. Middle: the tagline as the poster's visual anchor, `<p class="auth-poster__tagline">Private<br>communication,<br>without the<br>bloat.</p>` in Fraunces `poster` (clamp 40–64 px / 0.98, weight 600, tracking −0.025em, primary text, max-width 10ch); never split words awkwardly; the final word stays primary text (no gradient/italic trick). Bottom: optional small Azeret `overline` colophon `PRIVATE CORDIAL · SMALL CIRCLE · EST. 2026` in muted text with a 16 px Drop lead. Decorative oversized Drop watermark (`--poster-watermark-fg`, `aria-hidden`, bottom-right, partially cropped by the poster leaf's overflow hidden; never behind form fields or the tagline where it hurts readability).
- **Right invitation slip leaf:** `position: relative; z-index: var(--z-raised); margin-left: calc(-1 * var(--layout-auth-slip-overlap))`; width `var(--layout-auth-slip-w)` (432 px); `background: var(--slip-bg)`; border `var(--slip-border)` (1.5 px `border-ink`); radius `var(--slip-radius)` 4 px; box-shadow `var(--slip-shadow)` (5 px 5 px 0, zero blur); flat 4 px Cordial spine strip via `border-left: var(--slip-spine)` or an inset pseudo-element (not a blurred accent bar); padding `var(--slip-pad)` 24–28 px.
  - **Slip head:** row with Azeret Mono `overline` `VIMTO CORDIAL Co. — INVITATION No. 01` (8 px Drop lead, muted/secondary) and a right-aligned `NEW MEMBER` / `RETURNING MEMBER` stamp (brand-subtle bg, brand text, 1.5 px brand border, 2 px radius, Azeret Mono overline, no shadow; on <380 px slips it wraps below the overline). Heading `<h1>` in Fraunces `display-sm` 28/34 (Login: "Welcome back"; Register: "Create your account"). UI subcopy `body-md` secondary: Login "Sign in to your private corner of Vimto."; Register "Vimto is invite-only. You'll need a registration code to join.".
  - **Form:** `form` column gap 20 px (`--space-5`). Fields use the numbered ruled treatment in §2.3: Login `01 — Username`, `02 — Password`; Register `01 — Registration code` (full code stamp box with 16 px Drop prefix + 1.5 px ink outline + sunken fill + 2 px hard shadow), `02 — Username`, `03 — Display name`, `04 — Password`. Numbers are Azeret Mono `overline` muted, `aria-hidden`. Field labels visible, required hint present. Helpers/errors below fields as existing. Duplicate-username follow-up "Already yours? Log in instead" becomes an underlined brand link after the Username error (same behavior).
  - **Notices:** inline `Alert` becomes a stamp-like notice band at the top of the form (success/info/warning/danger tones unchanged): 1.5 px tone outline, tonal subtle background, 2 px radius, icon + message, 2 px hard print shadow optional; no blur/glow. It must remain announced (`role="status"` / `role="alert"` as currently implemented).
  - **Actions:** full-width primary **Sign in** / **Create account** stamp (`size="lg"`, 48 px; `loadingLabel` "Signing in…" / "Creating account…"; width stable while loading; label switched to spinner + loadingLabel; color/outline/shadow from §12.1). No secondary button beside it. Below: `auth-switch` centered UI `body-md` secondary text + underlined brand link (`Sign in` / `Create an account with a registration code.`) with 44 px touch hit area; hover underline offset 3 px; focus ring always visible. No Drop decoration on the switch.
  - **Safety/overflow:** the slip's hard shadow + overlapping poster both live in the grid's padding so they are never clipped by the viewport at 1024 px; the slip is never `overflow: hidden` (focus rings need room). Keep the DOM order poster → slip → heading; for screen readers the poster is `aria-hidden="true"` (tagline is decorative brand copy; the page `h1` is the slip heading) and the slip is the form landmark. The tagline remains available as visually hidden brand text on Login/Register or in the Splash document title if the team wants it in the accessibility tree; do not force screen readers to read decorative watermark/colophon.

**Compact desktop (768–1023 px)**

- Reduce poster width ratio and typography (`poster` may fall back to `display-lg` 32/38–40 px); keep the two-leaf silhouette while width allows (slip 380–400 px + poster ≥ 320 px) or drop the overlap to 0 and let the slip sit beside the poster; if poster column would fall under 280 px, switch to the mobile masthead + slip stack. Never let the slip exceed viewport height without vertical scroll; slip scrolls with the page, not an inner trap.

**Android / narrow (<768 px)**

- Single column, `min-height: 100dvh`, background canvas; optional compact poster masthead (~160–190 px, `--color-bg-canvas` + measure grid, padding 20–24 px + top safe-area inset): `Wordmark` 28–30 px top-left, tagline `display-sm` 28/34 stacking "Private communication," / "without the bloat." in Fraunces, 64 px Drop watermark/seal at right; muted Azeret colophon hidden below 360 px if needed. If viewport height is short (<600 px) or landscape, collapse the masthead to a 64 px band with wordmark + one-line tagline in UI/Fraunces 20/26 so the slip and primary action stay in the first viewport.
- Slip below masthead: width `calc(100% - 32px)`, margin 16px side (+ safe-area left/right), radius 4 px, border 1.5 px ink, `--shadow-print-3` (3 px 3 px), padding 18–20 px; no overlap; slip top overlaps the masthead bottom by 12 px optionally (z-raised) if it does not obscure the tagline. Fields 48 px touch heights, 16 px input text; code box 48 px; primary stamp 48 px full-width; switch link has 44 px hit height and safe-area bottom padding (`calc(24px + env(safe-area-inset-bottom))`). Soft keyboard must not hide focused field or primary button; page scrolls. No hover-only states; `:active` press works on touch (90 ms transform/shadow collapse).
- Splash/restore on mobile uses the same masthead tokens without the slip: seal md, wordmark 32, tagline display-sm, status line, Measure loader, bottom folio.

**Dark/light:** use semantic tokens only; the slip is surface-2 on dark (with taupe print shadow) and surface-1 on light (with ink print shadow); poster sits on canvas. Do not use opacity on text.

**Accessibility acceptance for auth composition:** existing focus order and initial-focus logic unchanged; poster/watermark/grid/folio are `aria-hidden`; slip `h1` is the single page heading; every field keeps its `<label>` (mono index is `aria-hidden`) and helper/error via `aria-describedby`; buttons keep visible labels and loading text; focus ring 2 px at 2 px offset with contrast ≥3:1 against slip and poster; no information is conveyed only by Drop/colour; reduced motion removes entrance transitions and press transforms; Playwright/TalkBack checks use roles/labels, not decorative classes.

---

### 2.31 Phase 1 authenticated shell composition (Cordial Press restyle contract)

This restyles the implemented `AuthenticatedShell`, `ProfileEditor`, and `HealthIndicator` without changing their behavior, API calls or copy; the Phase 1 `POST`/`PATCH`/logout logic and a11y live regions remain exactly as reconciled in `UX_SPEC.md` §1.2.

**Masthead header**

- Full-width `<header class="shell__header">` on `--color-bg-canvas`, 1.5 px `--color-border-ink` bottom rule, minimum height `--layout-masthead-min-h` (72 px desktop / 64 px mobile); inner row `max-width: var(--layout-shell-max-w)` (980 px) centered, padding 16px side (24px desktop) + safe areas.
- Left: `Wordmark` 26 px desktop / 22–24 px mobile (single `<h1>` "Vimto"). On ≥768 px, optional muted Azeret Mono overline `PRIVATE CELLAR` beside wordmark separated by a 1 px rule; hidden on mobile so identity fits.
- Right: **identity plate** — `Avatar` 40 px (image from Avatar URL when valid, else monogram on `--avatar-bg-cordial`) with 1.5 px ink ring + 2 px hard print shadow, display name in UI `heading-sm`/16 600 primary (truncate to ~18ch), `@username` in Azeret Mono `mono-sm` 12/16 secondary underneath (truncate). Sign out sits immediately right as `Button variant="danger-outline" size="md" iconLeft="log-out"` → **Sign out** tonal vermilion stamp (44 px min on touch; label never icon-only; no confirmation dialog in Phase 1). Mobile <480 px: identity block compresses — avatar 36 px, display name max 12ch with ellipsis, `@username` truncates within the remaining identity column (both lines stay visible; at <360 px allow the username to wrap under the header row if still readable); Sign out is never truncated and may move to its own full-width row below if the header cannot fit both blocks with 8 px gaps.
- No toast/glow/avatar gradient; no Drop next to the Sign out button.

**Main spread**

- `<main class="shell__main">`: `max-width: var(--layout-shell-max-w)`, centered, horizontal padding 24 px desktop / 16 px mobile (+ safe areas), top padding 28–32 px desktop / 20 px mobile, bottom padding 32 px + safe bottom. Background canvas (optionally an ultra-faint measure-grid only at the top band behind the leaves, never behind text; default clean).
- **Grid ≥ 900 px:** two leaves side by side, `grid-template-columns: minmax(0, 1.02fr) minmax(0, 1fr)`, `gap: var(--layout-shell-spread-gap)` (32 px), align-items start. Below 900 px (and all Android): single column, gap 20 px, leaves order Welcome leaf → Profile slip → (note stays under masthead above leaves). Browser memory note sits above the leaves as a full-width quiet notice band on all sizes.
- **Leaf material:** each leaf = `--slip-bg` (surface-2 dark / surface-1 light), `--slip-border` 1.5 px ink, `--slip-radius` 4 px, `--shell-leaf-shadow` 4 px 4 px 0 hard print shadow (`--shadow-print-4`; mobile 3 px), `--slip-pad` 24 px desktop / 18–20 px mobile. Leaves sit directly on canvas; no wrapper cards, no nested cards, no rounded 16 px SaaS cards. Both leaves have overline (Azeret Mono) → Fraunces heading → hairline rule.

**Welcome leaf ("You're in")**

- `position: relative; overflow: hidden` to crop the decorative Drop watermark (no interactive/focusables inside overflow hidden except buttons with enough padding; watermark lies behind text-free corner only; at mobile hide watermark or shrink to 72 px).
- Overline: `MEMBERSHIP · PRIVATE CELLAR` in Azeret Mono overline muted with 16 px Drop lead; top-right optional `CordialSeal` sm (40 px) or Drop watermark in `--poster-watermark-fg` (aria-hidden). Heading `<h2 id="welcome-title">` "You're in" in Fraunces `display-lg` 32/38 (desktop) / `display-sm` 28/34 (mobile) 600 WONK 1; body copy unchanged: "Your account is ready, {display name}. Communities, text channels, and voice are arriving in later phases — there is nothing to join or send yet." in UI `body-md` secondary, max-width 46ch.
- Upcoming list: `<ul aria-label="Arriving in later phases">` rendered as a **ledger table**, not cards: each row `grid-template-columns: 30px 24px minmax(0, 1fr) auto`, align center, min-height 48 px, 1 px `--color-border-subtle` rules between rows (first row top rule 1.5 px measure rule: 16 px Cordial segment + ink rule across). Columns: `01`/`02`/`03` in Azeret Mono `mono-sm` muted (`aria-hidden`); Lucide icon 20 px (`Users`, `MessageSquare`, `AudioLines` — decorative `aria-hidden`); label UI `label-md` primary ("Communities", "Messaging", "Voice"); right-aligned `Coming later` **stamp badge** (`badge` shape stamp: rectangular 18 px high, 2 px radius, 1.5 px `border-ink`, 1 px 1 px print shadow, Azeret Mono overline 12/16 600 secondary text on transparent/surface-2). On very narrow (<330 px) the badge wraps below the label; never truncate "Coming later" and never omit it (phase-honesty + disabled semantics are encoded by text, not colour). No checkboxes, no fake buttons, no hover lift on these non-interactive rows.
- Footer of leaf (optional): tiny folio `SHEET 01 · PRIVATE CELLAR` in muted Azeret Mono below a hairline, no fake account numbers.

**Profile slip**

- Overline `PROFILE · 01` in Azeret Mono muted; heading `<h2 id="profile-title">` "Profile" in Fraunces `headline` 22/28 600; helper text unchanged: "Signed in as @{username}. Usernames can't be changed in this release." in UI `body-md` secondary with `@username` in Azeret Mono `mono-sm` secondary (wrap naturally). A 1.5 px rule separates head from form.
- Status bands (instead of plain Alert boxes): success "Profile updated." = inline band with Check 16 px + UI text in `--color-success-fg` on `--color-success-bg-subtle`, 1.5 px success-fg outline, 4 px radius, 1 px hard print shadow, `role="status"`; error = TriangleAlert 16 px + message in danger-fg on danger-bg-subtle, 1.5 px danger-fg outline, `role="alert"` and focus as implemented. Full-width within slip; appear above fields; do not use Cordial red for errors or Drop inside error bands.
- Fields in order, stacked with 18–20 px gap: **Display name** (`01` optional index, ruled single-line field, helper "The name shown in chats."), **Bio** (`02`, boxed TextareaField with always-visible counter `{n} / 280` in Azeret Mono `mono-sm` aligned top-right in the label/meta row; helper/placeholder unchanged), **Avatar URL** (`03`, ruled single-line URL input; helper/placeholder unchanged, `inputMode="url"`, no Drop). Required Display name shows `(required)`; Bio/Avatar URL optional helper. No avatar color swatches. An avatar preview (40–48 px stamped Avatar using the form's current `avatarUrl` when valid or the saved user preview fallback — optional; if added, keep the existing rule that only valid http(s) URLs show an image and fallback to monogram on error) may sit left of the Display name label or above fields; simplest Phase 1 restyle: no new live preview, just the masthead avatar.
- Action row: **Save changes** primary Cordial **stamp** (`size="md"` desktop / `size="lg"` full-width stacked on mobile; loadingLabel "Saving changes…"; disabled when `!dirty || saving` → neutral surface-3, no shadow/outline, muted text) and **Discard changes** secondary/ghost stamp/underlined button (disabled when `!dirty || saving`; no shadow when disabled; focus visible). Layout: desktop row with Save left and Discard right (or Save right; keep Save first in DOM on mobile, stacked full-width, Save above Discard, 12 px gap). No confirmation dialog for Discard in Phase 1 (existing behavior). Press mechanics 90 ms; loading keeps width and focus.
- Character counter: always visible for Bio (`0 / 280` initial), tabular; updates live but is not a live region; `aria-describedby` links it (existing behavior).

**Browser memory-only notes**

- Auth screen devnote (`Browser preview: sign-in works, but your session ends when you reload this page.`) becomes a quiet **margin note** below the slip / at the bottom of the auth stage: a flat hairline-top note in Azeret Mono `mono-sm` / UI caption muted with an Info 14–16 px icon (decorative), centered, max 46ch. Not inside a rounded card or patterned box. It appears only when not running in Tauri (existing `isTauriRuntime` logic).
- Shell session-persisted note (`This session is kept in memory only and ends when you reload the app.`) becomes a full-width notice band above the two leaves: `Info` 16 px decorative icon + UI `body-sm` secondary text on `--color-bg-surface-1`, 1.5 px `--color-border-ink` top/bottom rules (or a quiet stamped slip at 4 px radius, 1 px hard print shadow), padding 10–12 px 14 px. Plain tonal band only — no left-accent stripe, no nested card. Role/announcement unchanged. Never use warning honey or vermilion for this dev-only note.

**Colophon footer**

- `<footer class="shell__footer">` directly below the spread, `max-width: var(--layout-shell-max-w)` centered, top rule `--shell-colophon-border` plus 1.5 px ink rule at desktop; padding 14–16 px horizontal / 20 px vertical + safe bottom; flex row wrap between (left) **server line** and (right) optional muted folio `VIMTO · CORDIAL PRESS` (decorative).
- Server line uses Azeret Mono `mono-sm` 12/16 tabular/uppercase-friendly text: Check/LoaderCircle/TriangleAlert 14–16 px + `Server: checking…` (LoaderCircle static/rotating reduced-motion), `Server: connected` + `{application} v{version}` in muted secondary (`title` shows `Backend: {URL}`), or `Server: unreachable` + **Retry** stamp-ghost text button (underlined, 44 px touch target, label "Retry"; `title`/screen-reader detail includes backend URL and error). `role="status"` `aria-live="polite"` as implemented. No Drop in the health line; no color-only status — icon + text. Error state uses danger-fg text/icon, not Cordial red.
- If the preview footer folio would wrap onto a new line on mobile, keep the server line first and let folio take its own line, muted.

**Responsive summary for Phase 1 shell**

| Viewport | Masthead | Leaves | Profile actions | Notes/colophon |
|---|---|---|---|---|
| ≥1024 px | 72 px; wordmark 26 + `PRIVATE CELLAR` overline left; identity plate + Sign out stamp right | Two leaves side by side, 32 px gutter, max 980 px | Row: Save + Discard, auto width (≥120 px), md stamps 40 px | Memory note above leaves; colophon single row left server/right folio |
| 768–1023 px | 72 px; overline hidden if tight; identity plate compresses | ≤900 px: single column stack, 20 px gap; or side-by-side only if both leaves ≥ 300 px (prefer stack) | Row, Save + Discard | Colophon wraps as needed |
| <768 px | 64 px min; wordmark 22–24 + identity (avatar 36, display name truncate, @username mono) + Sign out stamp 44 px; allow second row if <360 px | Single column, 16 px side margins + safe areas; leaf padding 18–20 px; shadow 3 px | Stacked full-width: Save changes (48 px) above Discard changes (48 px ghost/outline) | Memory note above leaves full-width; colophon stacked, 24 px bottom padding + safe inset |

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
| **Connecting** | voice / video | Peer avatar stamp/name on the opaque call stage card + "Connecting…" + subtle neutral progress | **End call** — tonal `danger-outline` stamp (vermilion PhoneOff + label, 52–60 px) while media is not yet active | Esc/Back ignored; End call active; focus heading | "Connecting…" |
| **Active voice** | voice | Centered opaque call stage card (`--call-card-bg`, 1.5 px ink outline, `radius-xl` 10 px, hard print shadow): remote avatar stamp (112–160 px, ink ring) with honey CordialMeasure speaking ticks on speech (static under reduced motion), peer name in Fraunces `headline`, "Connected" + duration (Azeret Mono `mono-sm` tabular), neutral "You are muted" status when muted | **Mute microphone** neutral circular stage control (Mic/MicOff, `aria-pressed` = muted, visible "You are muted" status; never vermilion) + **End call** (solid vermilion `#A8321D`, PhoneOff + explicit label, 52–60 px, 4 px stamp radius with ink outline, hard 2 px print shadow, 90 ms press). No camera. | Focus heading then controls; Esc/Back ignored; shell inert; End call ends | "Connected" / "02:14"; "You are muted" |
| **Active video** | video | Full-bleed remote video on `--color-stage-bg` (or avatar stamp + "{Name}'s camera is off" on `#27211B`), top header and bottom controls on functional neutral ink scrim `--color-stage-scrim`, mirrored self-view PiP (`aria-hidden`), 8 px radius | **Mute microphone** toggle (neutral circular stage control, `aria-pressed` = muted), **Camera** toggle (`aria-pressed` = camera on; accessible name "Camera"; visible status "Camera off" when off; neutral controls with icon swap), **End call** (solid vermilion `#A8321D`, PhoneOff + label, larger 60 px, stamp radius + hard print shadow) | Same as active voice; controls reachable via Tab; self-view decorative; safe-area padding | "Connected · 02:14"; "Camera off" status; "You are muted"; camera permission toast if re-enable fails |
| **Reconnecting** | voice / video | Active layout with opaque "Reconnecting call…" status chip + neutral progress (outlined tally on the ON AIR strip); End call always available | **End call** enabled (solid vermilion, PhoneOff + label); Mute/Camera disabled with explanation "Reconnecting call…" | Esc/Back ignored; focus retained on End call/heading; 10 s window then ended(connection-lost) | "Reconnecting call…" |
| **Ended — no answer** | either | Centered disposition text on the stage | **Close** (optional if auto-dismissing) | Auto-dismiss after 2 s; Close immediately; focus returns to invoker | "No answer" |
| **Ended — declined** | either | Disposition text | **Close** (auto-dismiss 2 s) | Same | "Call declined" |
| **Ended — unavailable** | either | Disposition + helper | **Close** (auto-dismiss 2 s) | Same | "Unavailable"; "@{username} is offline." / "@{username} is on another call." |
| **Ended — remote ended** | either | Disposition text | Auto-dismiss after 1.5 s (Close available) | Same | "{Name} ended the call." |
| **Ended — connection lost** | either | Disposition text | **Close** (auto-dismiss 2 s if not yet dismissed; copy persists until dismissed when triggered from alert) | Same | "Call ended — connection lost." |
| **Canceled before answer (callee toast)** | either | Callee overlay dismisses; stamped toast shown | — | Toast non-blocking | "Missed call from {name}." |
| **Camera off (video connected)** | video | Remote tile shows peer avatar stamp + "{Name}'s camera is off"; local self-view placeholder "Camera off"; audio continues | Camera toggle remains enabled to retry; if permission blocked on retry, show toast "Camera access is blocked. Allow camera access in your device settings." and toggle stays off | — | Status chip "Camera off"; self-view not announced |
| **Remote video unavailable** | video | Remote tile shows peer avatar stamp + "{Name}'s video is unavailable." Audio continues | Same as active video | — | Status text |

### 4.3 MessageComposer states

| State | Field | Send button | Helper/above-composer | Notes |
|---|---|---|---|---|
| Empty, online | Placeholder "Message #{channel}", focused or not | Disabled (unless whitespace only) | None | Enter does nothing on empty |
| Typing | Auto-grows to cap | Enabled | Counter appears at ≥ 1,800 chars | Typing signal throttled |
| At limit | Blocks further input | Enabled | Counter "2,000 / 2,000" | Pasted overflow trimmed; helper message |
| Sending (optimistic) | Cleared, keeps focus | Disabled until text entered | None | Pending row shows "Sending…" |
| Offline | Read-only/disabled, value preserved | Disabled | "You're offline. Reconnect to send messages." | Draft retained; on reconnect editable |
| Channel read-only | Replaced by notice | Not shown | "You don't have permission to send messages in this channel." | Defensive |
| Rate limited | Value retained, editable; Send shows countdown/disabled | Disabled | Alert "You're sending messages too quickly. Try again in {seconds} seconds." | Parent clears alert when timer ends |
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
11. **Cordial Press signature check (`BRAND.md`, `DESIGN_TOKENS.md` §0/§7/§10.1/§12):** every stamp uses 1.5 px `border-ink` + hard zero-blur `--shadow-print-*`, 4 px radius, 90 ms press (hover lift on fine pointers only; reduced-motion fallback); primary/secondary/danger-outline/danger states match; ghost/link controls stay quiet. The CordialDrop appears only in approved roles (wordmark tittle, unread/new, registration-code prefix, seal, app icon/folio lead) with exact path; CordialMeasure is the only dynamic meter (voice/typing/Splash); Seal + folio replace old icon-disc empty states; Azeret Mono overlines/indices/timestamps are legible at 12 px minimum and absent from paragraphs; Fraunces is limited to named display/masthead roles; message body stays 16 px UI sans. No blurred shadows, glow, glass, gradients (only functional neutral video scrim), emoji icons, pill-shaped controls, nested cards, rotated stickers, or cool-tinted neutrals. Destructive/error never uses Cordial red or Drop.
