# Vimto Wireframes

**Status:** Phase 0 design baseline  
**Related:** `docs/design/UX_SPEC.md`, `docs/design/DESIGN_TOKENS.md`, `docs/design/COMPONENTS.md`.

These are **structural, low-fidelity ASCII wireframes** for the Phase 0 design baseline. They are not pixel mockups. Real UI uses the **Cordial Ink** dark-first theme (warm ink/oat-paper neutrals + deep cordial-red accent; see `DESIGN_TOKENS.md` §0), Lucide outline icons, generated-color avatars, safe-area insets, and the exact copy in `UX_SPEC.md` §6. An ellipsis inside a frame is shown as `...` for monospace stability; the shipped UI uses `…`. Visual revisions changed colors, typography, radii, and depth only; these ASCII layouts are intentionally unchanged.

## Legend

| Marker | Meaning |
|---|---|
| `[ Label ]` | Button, link, tab, or pressable control. Brackets are annotation only. |
| `[x]`, `[v]`, `[<]`, `[...]` | Close, confirm/check, Back, More actions. |
| `>` | Currently selected item/tab/screen. |
| `#` | Text channel (rendered with a Hash icon). |
| `~` | Voice channel (rendered with a Volume2 icon). |
| `(AV)`, `(SA)` | Generated initials avatar, e.g. Alex, Sam. `(AV)` = Alex, `(SA)` = Sam, `(JO)` = Jo, `(MA)` = Max, `(LE)` = Lee, `(HH)` = Hearth & Home, `(DG)` = Design Guild, `(GW)` = Game Night. |
| `@`, `~`, `-`, `c` | Compact ASCII presence in narrow member columns: `@` Online, `~` In voice, `c` In a call, `-` Offline. Real UI shows icon + text label, never color alone. |
| `(!)` | Offline / warning / error icon. |
| `(o)` | Live voice indicator icon. |
| `(spinner)` | Progress indicator (static under reduced motion). |
| `====` | Bottom-sheet drag handle (decorative). |
| `[status bar]` / `[gesture bar]` | Android safe-area / system bar regions; content pads with `env(safe-area-inset-*)`. |

Dashed lines `---` inside a frame represent pane dividers, not literal text. Frames are drawn at a fixed character width so they remain readable in monospace. Desktop frames are 84–96 columns; Android frames are 44 columns.

---

## 1. Register (invite code required) — desktop

Centered 420 px card on `--color-bg-canvas`. Android renders the same fields in a full-height vertical scroll with 24 px side padding and a 48 px full-width primary button. The registration code is a single-use account-creation code, distinct from a community invite code.

```text
+----------------------------------------------------------------------------------------------+
|  Vimto                                                                                       |
|                                                                                              |
|                             +------------------------------------------+                     |
|                             |  Create your account                     |                     |
|                             |                                          |                     |
|                             |  Vimto is invite-only. You'll need a     |                     |
|                             |  registration code to join.              |                     |
|                             |                                          |                     |
|                             |  Registration code (required)            |                     |
|                             |  +----------------------------------+    |                     |
|                             |  | e.g. REG-7K2Q-9XPD               |    |                     |
|                             |  +----------------------------------+    |                     |
|                             |  Ask the person who invited you for a    |                     |
|                             |  code.                                   |                     |
|                             |                                          |                     |
|                             |  Username (required)                     |                     |
|                             |  +----------------------------------+    |                     |
|                             |  | e.g. alex_v                      |    |                     |
|                             |  +----------------------------------+    |                     |
|                             |  3-20 characters: letters, numbers, and  |                     |
|                             |  underscores.                            |                     |
|                             |                                          |                     |
|                             |  Display name (required)                 |                     |
|                             |  +----------------------------------+    |                     |
|                             |  | Alex                             |    |                     |
|                             |  +----------------------------------+    |                     |
|                             |                                          |                     |
|                             |  Password (required)            [Show]   |                     |
|                             |  +----------------------------------+    |                     |
|                             |  | ................................ |    |                     |
|                             |  +----------------------------------+    |                     |
|                             |  At least 8 characters.                  |                     |
|                             |                                          |                     |
|                             |           [ Create account ]             |                     |
|                             +------------------------------------------+                     |
|                                                                                              |
|                    Already have an account?  [ Sign in ]                                     |
|                                                                                              |
+----------------------------------------------------------------------------------------------+
```

**Interaction labels**

- `[Show]` is a labelled icon button (`Show password` / `Hide password`, `aria-pressed`). It sits inside the Password field's trailing edge.
- `[ Create account ]` is the only primary action; during submit it reads `Creating account...` with an inline spinner and the fields become read-only.
- Inline errors replace the helper text below the relevant field (danger icon + text, e.g., `That registration code isn't valid or has already been used.`). Form-level alerts (rate limit, offline, server error) appear above the button in an alert block.
- Success never signs the user in directly: navigate to **Login** with username prefilled, banner `Account created. Sign in to continue.`, focus on Password.

```text
+----------------------------------------------+
|  Create your account                         |
|                                              |
|  Registration code (required)                |
|  +----------------------------------------+  |
|  | REG-9X2Q-7KPD                          |  |
|  +----------------------------------------+  |
|  (!) That registration code isn't valid or   |
|      has already been used.                  |
|                                              |
|  [ Create account ... (spinner, disabled) ]  |
+----------------------------------------------+
```

The error example above shows the field-level error anatomy; the success path moves to Login (§2).

---

## 2. Login — desktop

Same 420 px card layout. Android stacks identically, full-height scroll with safe-area top padding. Focus starts on Username (or Password when arriving from Register with username prefilled).

```text
+----------------------------------------------------------------------------------------------+
|  Vimto                                                                                       |
|                                                                                              |
|                             +------------------------------------------+                     |
|                             |  Welcome back                            |                     |
|                             |                                          |                     |
|                             |  [v] Account created.                    |                     |
|                             |      Sign in to continue.                |                     |
|                             |  Username (required)                     |                     |
|                             |  +----------------------------------+    |                     |
|                             |  | alex                             |    |                     |
|                             |  +----------------------------------+    |                     |
|                             |                                          |                     |
|                             |  Password (required)            [Show]   |                     |
|                             |  +----------------------------------+    |                     |
|                             |  | ................................ |    |                     |
|                             |  +----------------------------------+    |                     |
|                             |                                          |                     |
|                             |                                          |                     |
|                             |                                          |                     |
|                             |              [ Sign in ]                 |                     |
|                             |                                          |                     |
|                             +------------------------------------------+                     |
|                                                                                              |
|                    New to Vimto?  [ Create an account ]                                      |
|                    (Create an account with a registration code.)                             |
|                                                                                              |
+----------------------------------------------------------------------------------------------+
```

**States & copy (outside the resting frame)**

- Submitting: button becomes `Signing in...` with inline spinner; fields read-only.
- Wrong credentials: form alert `Incorrect username or password.`; focus returns to Password; never say which field was wrong.
- Rate limited: `Too many attempts. Try again in {seconds} seconds.` with countdown-disabled button.
- Offline: `You're offline. Connect to the internet to sign in.` plus the ConnectionBanner at top.
- Expired session arrival: info banner `Your session has expired. Sign in again.` replaces the success banner.
- On success: validate stored `lastCommunityId`; restore that community and its last channel, else first community, else open **No communities** empty state (§13A). The Login screen itself has no "Remember me" control.

---

## 3. Desktop main layout — community + text channel

Default desktop at ≥1024 px: 72 px rail (drawn 9 cols), 240 px sidebar (22 cols), flexible content (44 cols in this schematic; wider in real pixels), optional 240 px member list (16 cols) default open at ≥1280 px. Shown with member list open, no voice connection.

```text
+---------+----------------------+--------------------------------------------+----------------+
|   (V)   | Hearth & Home    [v] | # general                    [Members] [i] | Members (5)    |
|         |                      |--------------------------------------------|                |
|         |                      |                                            | -------------- |
|         | TEXT CHANNELS        |                                            | OWNER          |
|[Friends]|># general            |                                            | (AV) Alex   You|
| [HH]    | # random         (3) |-------------------------------- Today -----| ADMIN          |
| [DG]    | # off-topic          | (SA) Sam   10:02 AM                        | (SA) Sam    ~  |
| [GW]  . |                      | Hello everyone! Welcome to Hearth & Home.  | MEMBERS        |
|         | VOICE CHANNELS       |                                            | (JO) Jo     @  |
|         | ~ Lounge         (2) | (AV) Alex (You)  10:03 AM                  | (MA) Max    @  |
|         | ~ AFK                | Happy Friday!                              | (LE) Lee    -  |
|         |                      |                                            |                |
|         |                      | [x] This message was deleted.              |                |
|         |                      |                                            |                |
|         |                      |                                            |                |
|         |                      | Sam is typing...                           |                |
|  [+]    |----------------------|+------------------------------------------+|                |
|         | (AV) Alex        [*] || Message #general                  [Send] ||                |
| [You]   |                      |+------------------------------------------+|                |
+---------+----------------------+--------------------------------------------+----------------+
```

**Interactive elements and behavior**

| Element | Label / action |
|---|---|
| Rail `(V)` | Product mark / app identity (decorative). |
| Rail `[Friends]` | Opens Friends; tooltip `Friends`; shows pending-request badge when > 0. |
| Rail `[HH]` (selected) | Community `Hearth & Home`; selected indicator bar on the left edge (4×28 px, Cordial brand token) + selected background; tooltip shows name. |
| Rail `[DG]`, `[GW] .` | Other communities; `.` = unread dot (accessible `Game Night, unread messages`). |
| Rail `[+]` | `Join community`; opens Join dialog (§UX F-03 / O1). |
| Rail `[You]` | `You / Settings`; opens Settings (§11). |
| Sidebar header `[v]` | Community menu: `Community settings` (owner/admin only), `Leave community` (members; not in v1 admin frame). |
| Sidebar `># general` | Selected text channel; `>` is the selected background + left indicator in real UI. `aria-current="page"`. |
| Sidebar `# random (3)` | Unread count badge `3`; bold name + count; accessible `3 unread messages`. |
| Sidebar `~ Lounge (2)` | Voice channel with 2 connected; selecting opens voice view and never activates the mic. |
| Sidebar user panel `[*]` | Settings gear button labelled `Settings`; panel shows avatar, display name, `@username` (truncated if long), own presence text `Online`. |
| Content header `[Members]` | Toggles the member list (`aria-expanded`); hidden when no channel is open. |
| Content header `[i]` | Channel info / community settings shortcut for owner/admin (in v1 this is the channel menu: `Community settings` if allowed, `Copy channel name` not required). |
| Messages | Hover/focus reveals Copy text + More actions `[...]`; More menu: `View profile`, `Delete message` (own messages only). |
| Composer | Placeholder `Message #general`; `[Send]` disabled until text is entered; Enter sends, Shift+Enter newline on desktop. |
| Member list | Clicking a member opens their profile; presence text is rendered in real UI (icon + label). `[Members]` hidden in compact layouts unless drawer opened. |

**Notes:** The rail and sidebar do not scroll with messages. Content header is sticky; message list scrolls between header and composer. No "voice connected" bar is shown because the user is not in voice. If a new message arrives while scrolled up, a floating `New messages` button (rectangular, 6 px radius) with a down arrow appears just above the composer.

---

## 4. Desktop voice channel view + connected voice bar

Same desktop shell; `["~ Lounge"]` selected. The microphone is requested only after the user activates `[ Join voice ]`. The frame shows the **connected** state: two participant tiles, status row, and the 64 px VoiceControlBar spanning the content + member-list columns.

```text
+---------+----------------------+--------------------------------------------+----------------+
|   (V)   | Hearth & Home    [v] | ~ Lounge                     [Members] [i] | Members (5)    |
|         |                      |--------------------------------------------|                |
|         |                      |                                            | -------------- |
|         | TEXT CHANNELS        |  +-----------------+  +-----------------+  | OWNER          |
|[Friends]| # general            |  |   (SA) Sam      |  |   (AV) Alex     |  | (AV) Alex   You|
| [HH]    | # random         (3) |  |    [speaking]   |  |  (You) Connected|  | ADMIN          |
| [DG]    | # off-topic          |  +-----------------+  +-----------------+  | (SA) Sam    ~  |
| [GW]  . |                      |                                            | MEMBERS        |
|         | VOICE CHANNELS       |  Connected to Lounge (2)                   | (JO) Jo     @  |
|         |>~ Lounge        (2)  |  Browse other channels - voice stays on.   | (MA) Max    @  |
|         | ~ AFK                |                                            | (LE) Lee    -  |
|         |                      |                                            |                |
|         |                      |                                            |                |
|         |                      |                                            |                |
|         |                      |                                            |                |
|         |                      |                                            |                |
|  [+]    |                      |                                            |                |
|         |----------------------+--------------------------------------------+----------------+
| [You]   | (AV) Alex        [*] | (o) Lounge  Voice connected (2) [Mic] [Deaf] [Disconnect]   |
|         |                      +-------------------------------------------------------------+
+---------+----------------------+--------------------------------------------+----------------+
```

**Connected-state details**

- Participant tile (md): surface-2, radius 12 px, 1 px border, centered 64–72 px initials avatar, speaking ring, name + `You` badge; muted/deafened states add MicOff/HeadphoneOff icons with visible `Muted` / `Deafened` text (none shown in this frame).
- Status row `Connected to Lounge (2)` + helper `Browse other channels - voice stays on.` live in the channel view; the persistent proof is the VoiceControlBar.
- VoiceControlBar (64 px, spans content + member list; on compact it spans from the rail/sidebar edge to the window edge):
  - Left: AudioLines icon + `Lounge` (button that opens the voice channel view) + `Voice connected · 2 connected` status. While reconnecting, this reads `Reconnecting voice...` with a progress glyph.
  - `[Mic]`: toggle, accessible `Mute microphone`, `aria-pressed`; when muted reads `Unmute`/icon swaps and status announces `You are muted`. Tooltip includes `Ctrl+Shift+M`.
  - `[Deaf]`: toggle, accessible `Deafen`; when deafened forces muted mic and disables `[Mic]` with explanation `Undeafen to change your microphone.`
  - `[Disconnect]`: danger-outline button with PhoneOff icon; accessible name `Disconnect from Lounge`; ends voice, removes the bar, shows toast `Disconnected from Lounge.`

**Other states of this screen (not separately drawn)**

- **Not connected, empty:** participant grid area replaced by `EmptyState`: `No one's here yet` / `Join voice to start talking. Your microphone stays off until you join.` / primary `[ Join voice ]`; no bar; no permission prompt has occurred.
- **Not connected, occupied:** participant tiles + primary `[ Join voice ]` (or `[ Switch here ]` with caption `You're connected to General.` when already in another channel). Member list shows `~` for connected users.
- **Requesting permission:** CTA disabled and reads `Requesting microphone access...`; OS prompt appears; `[ Cancel ]` available.
- **Permission denied / no mic:** inline alert `Microphone access is blocked. Allow microphone access in your device settings, then try again.` + `[ Try again ]` (+ `[ Open settings ]` on Android when permanently denied). No bar appears. Alternate copy: `We couldn't find a microphone. Connect one and try again.`
- **Connecting:** status `Connecting...` + `[ Cancel ]`.
- **Connected, muted:** `[Mic]` swaps to MicOff and pressed styling; bar status adds `· You are muted`.
- **Reconnecting:** bar stays, status `Reconnecting voice...`; Mic/Deafen disabled; `[Disconnect]` active; after 15 s the bar is removed and an alert offers `[ Reconnect ]` / `[ Dismiss ]`.
- **Switching channels:** selecting another voice channel while connected shows that channel view with primary `[ Switch here ]`; activating it shows connecting state in the target; toast on success `Switched to Lounge.` / failure falls back to reconnect or disconnect error.

---

## 5. Android — channel list (Communities tab)

44-column frame; 42-column content area. Bottom tab bar is visible on root tabs; the integration hint below is annotation, not UI copy. No voice connected.

```text
+------------------------------------------+
|[status bar / safe-area inset]            |
| (HH) Hearth & Home                  [v]  |
|------------------------------------------|
| TEXT CHANNELS                            |
| # general                          (3)   |
| # random                                 |
| # off-topic                              |
|                                          |
| VOICE CHANNELS                           |
| ~ Lounge                  (SA)(JO) +1    |
| ~ AFK                                    |
|                                          |
|                                          |
|                                          |
|                                          |
|------------------------------------------|
| [Communities]     [Friends (2)]     [You]|
|[gesture bar / safe-area inset]           |
+------------------------------------------+
```

**Interaction labels**

- Whole header `(HH) Hearth & Home [v]` is a button (`aria-haspopup="dialog"`, `aria-expanded`); tapping opens the **Your communities** bottom sheet: current community marked `Current`, other communities, and a `[+ Join with code]` row. `[v]` is a ChevronDown icon in real UI.
- Channel rows are 48 px touch targets. Text channel `# general` shows an unread count badge `(3)`; voice channel `~ Lounge` shows overlapping participant avatars + count `+1` (three total); accessible label `Lounge, voice channel, 3 people connected`.
- Tapping a text channel pushes **Chat** (§6). Tapping a voice channel pushes the voice channel view with participant tiles and the explicit `[ Join voice ]` button. **No microphone permission is requested from this screen.**
- Bottom tab bar is 56 px + safe-area inset: `[Communities]` (current, brand color + indicator), `[Friends (2)]` (pending request count badge), `[You]`. Nav semantics (`<nav aria-label="Primary">`, `aria-current="page"`), not ARIA tabs.
- The tab bar is visible only on the three root tabs; pushed screens hide it and show a Back button in a 56 px app bar.

**States**

- No communities: the content area is replaced by the **No communities** empty state (§13A) with `[ Join with code ]`; the community header is hidden or shows `Vimto` with a `[+ Join]` action.
- Loading: 6 skeleton rows + 2 overline skeletons + skeleton header button.
- Empty community: `No channels yet` / `An owner or admin hasn't created channels yet. Check back soon.`
- Error: `We couldn't load this community.` + `[ Try again ]`.
- Offline (cached): reads read-only; ConnectionBanner sits above the community header; `[+ Join with code]` in the switcher sheet disabled.

---

## 6. Android — chat (text channel, pushed screen)

44-column frame. Top safe-area inset, 56 px app bar with Back, message list scroll, reserved typing line, composer above bottom safe-area inset. Tab bar is hidden. The dashed line inside the composer and message area are structural separators, not literal UI text.

```text
+------------------------------------------+
|[status bar / safe-area inset]            |
| [<] # general          [Members] [...]   |
|------------------------------------------|
|                                          |
| --------------- Today ----------------   |
| (SA) Sam  10:02 AM                       |
| Hello everyone! Welcome to Lounge.       |
| Welcome!                                 |
|                                          |
| (AV) Alex (You)  10:03 AM                |
| Happy Friday!                            |
|                                          |
| [x] This message was deleted.            |
|                                          |
|                                          |
|                                          |
| Sam is typing...                         |
|+----------------------------------------+|
|| Message #general              [Send]   ||
|+----------------------------------------+|
|[gesture bar / safe-area inset]           |
+------------------------------------------+
```

**Interaction labels & mobile rules**

- `[<]` = Back (pops to channel list; active voice connection, if any, stays alive and mini-bar remains).
- `[Members]` opens the member list panel/sheet; `[...]` opens channel actions (owner/admin: `Community settings` when allowed).
- Message **More actions** `[...]` is a 44 px button visible at the top-right of each message on Android (not drawn on every row here for clarity). **Long-press** (~500 ms) on a message opens an action sheet with `View profile`, `Copy text`, and `Delete message` (own messages only). Both paths lead to the same actions.
- Tapping own message `[...]` → `Delete message` → confirmation dialog: `Delete message?` / `This can't be undone.` / `[ Cancel ]` `[ Delete ]`. After confirm, row becomes the tombstone `[x] This message was deleted.` (italic muted text; no actions).
- Composer: placeholder `Message #general`; on Android, Enter inserts a newline and the visible `[Send]` button (44 px) sends. Disabled when empty/whitespace. Composer grows to 4 lines then scrolls internally.
- If scrolled up and a new message arrives, a floating `[ New messages ↓ ]` button (rectangular, 6 px radius) appears just above the composer; tapping it scrolls to newest and hides the button.
- If the message list is empty, it shows `This is the start of #general.` / `Say hello - your first message will appear here.` with the composer still active (§13C).
- Offline: ConnectionBanner appears above the app bar; composer disabled with helper `You're offline. Reconnect to send messages.` Cached messages remain visible (§14).

**Mobile member list (not separately drawn):** tapping `[Members]` opens a full-height panel or sheet grouped by role/presence with member rows. Tapping a row opens the profile sheet; closing returns focus to `[Members]`.

---

## 7. Android — voice connected: mini-bar + expanded sheet

### 7A. Root tab with mini-bar

While connected to voice, the 56 px mini-bar slides up above the bottom tab bar on root tabs (on pushed screens like Chat it sits at the bottom edge above the safe-area inset, replacing the tab bar row). It stays visible while browsing channels and never auto-disconnects.

```text
+------------------------------------------+
|[status bar / safe-area inset]            |
| (HH) Hearth & Home                  [v]  |
|------------------------------------------|
| TEXT CHANNELS                            |
| # general                          (3)   |
| # random                                 |
| # off-topic                              |
|                                          |
| VOICE CHANNELS                           |
| ~ Lounge                  (SA)(JO) +1    |
| ~ AFK                                    |
|                                          |
|                                          |
|------------------------------------------|
| (o) Lounge (2) [Mute][Deafen][Disconnect]|
| [Communities]     [Friends (2)]     [You]|
|[gesture bar / safe-area inset]           |
+------------------------------------------+
```

- Left region (approx. 60% of bar) is one large button: AudioLines icon + channel name + participant count + tiny live indicator. Accessible label `Voice controls for Lounge`; tapping (or swiping up on the bar) opens the expanded sheet (7B).
- `[Mute]`, `[Deafen]`, `[Disconnect]` are 44×44 icon buttons in the real UI (labels shown here for readability; accessible names `Mute microphone`, `Deafen`, `Disconnect from Lounge`). Disconnect uses danger-ghost icon styling. While reconnecting, the status line shows `Reconnecting voice...`, mute/deafen are disabled, and Disconnect stays active.
- **Disconnect** ends the voice session and removes the mini-bar: toast `Disconnected from Lounge.` Closing the expanded sheet never disconnects.
- The bar sits above the tab bar; on pushed Chat screens there is no tab bar, so the mini-bar docks at the bottom safe-area edge and the composer leaves room above it.

### 7B. Expanded voice sheet (Android BottomSheet)

Opened by tapping the left region of the mini-bar. The app behind is dimmed by the scrim and inert. The sheet scrolls internally if content exceeds 80% viewport height; bottom padding includes the gesture-bar inset.

```text
+------------------------------------------+
|[dimmed channel list behind scrim]        |
|[dimmed app content / scrim]              |
|+----------------------------------------+|
||                 ====                   ||
||  Lounge                      [Close x] ||
||  Voice connected - 2 people            ||
||                                        ||
||  +------------------+ +--------------+ ||
||  | (SA) Sam         | | (AV) Alex    | ||
||  | Speaking         | | You - Conn.  | ||
||  +------------------+ +--------------+ ||
||                                        ||
||  [ Mute ]   [ Deafen ]   [ Disconnect ]||
||                                        ||
||  [ View channel ]                      ||
||  [gesture bar / safe area]             ||
|+----------------------------------------+|
+------------------------------------------+
```

- Title `Lounge` + `Voice connected · 2 people` (or `Reconnecting voice...`). Close `[Close x]` is a 44 px icon button; scrim tap, swipe-down, Back, and Esc also close without disconnecting.
- Participant tiles/list show avatar, name, speaking ring/status, `You`, and MicOff/HeadphoneOff text when muted/deafened.
- Large labelled controls with icons: `[ Mute ]` toggle (accessible `Mute microphone`, `aria-pressed`; label/status `You are muted` when active), `[ Deafen ]` toggle (disables mute while deafened with helper `Undeafen to change your microphone.`), `[ Disconnect ]` danger solid with PhoneOff icon (`Disconnect from Lounge`).
- `[ View channel ]` closes the sheet and navigates to the voice channel view. Focus is trapped in the sheet and returns to the mini-bar on close.

---

## 8. Incoming call overlay (1:1, voice or video)

Full-viewport overlay at `--z-call-overlay`; shell behind is inert. Desktop centers the content in a 420 px stage card on the fixed opaque warm-ink stage (`--color-stage-bg` `#11100D`); Android fills the screen behind status/navigation bars, pads controls with safe-area insets, and keeps buttons ≥ 48 px. The wireframe shows the shared centered composition. There is **no close X**, and Esc/Android Back are ignored until Accept or Decline.

```text
+----------------------------------------------------------+
|                                                          |
|                        (  Sam  )                         |
|                     [112 px avatar]                      |
|                                                          |
|                          Sam                             |
|                         @sam                             |
|                                                          |
|                  Incoming video call                     |
|                                                          |
|                                                          |
|           [ Decline ]              [ Accept ]            |
|                                                          |
|      Calls ring only while Vimto is open. 30s timeout.   |
|                                                          |
+----------------------------------------------------------+
```

**Interactive labels**

- Avatar has a slow breathing ring (static under reduced motion). Copy reads `Incoming voice call` or `Incoming video call`.
- `[ Decline ]`: danger-outline button, PhoneOff icon, accessible `Decline call from Sam`. Ends ringtone immediately and sends decline; overlay closes; caller sees `Call declined`.
- `[ Accept ]`: primary brand button, Phone (or Video) icon, accessible `Accept voice call from Sam` / `Accept video call from Sam`. Requests microphone (and camera for video; camera denial offers `Continue voice only`) only after this explicit press, then transitions to active call.
- Initial focus is on the overlay heading (not either button) to avoid accidental accept/decline; Tab moves to Decline, then Accept. 30-second ring timeout dismisses the overlay; caller sees `No answer`. If the caller cancels first, overlay dismisses and a toast shows `Missed call from Sam.`
- A looping ringtone plays if the app is open/foreground (stops on accept/decline/cancel/timeout); the overlay + text is the primary signal. No push/OS call UI in v1.
- **Outgoing ringing (caller side):**

```text
+--------------------------------------------+
|                  (  Sam  )                 |
|                   [avatar]                 |
|                                            |
|               Calling Sam...               |
|                  Ringing...                |
|                                            |
|                 [ Cancel ]                 |
|                                            |
+--------------------------------------------+
```

  Outgoing shows `[ Cancel ]` (secondary, PhoneOff icon); Esc/Back cancel. Timeout after 30 s → `No answer`; decline → `Call declined`; busy/offline → `Unavailable` with `@sam is offline.` or `@sam is on another call.` Disposition states auto-dismiss after ~2 s or on `[ Close ]`.

---

## 9. Active video call — Android (full-screen overlay)

Fills viewport edge-to-edge on the fixed warm-ink stage (`--color-stage-bg`); remote video is the stage; self-view is a decorative (`aria-hidden`) mirrored PiP; header and controls sit on the functional neutral ink scrim (`--color-stage-scrim`) with safe-area padding. The whole frame is the call overlay (no tab bar, no shell). Desktop uses the same top header + bottom control cluster with the self-view 120×160 px top-right. The scrim is allowed only for legibility over video; it is never a colored or decorative gradient.

```text
+------------------------------------------+
|[status bar / safe-area inset]            |
| Sam                 Connected  02:14     |
|                                          |
|+----------------------------------------+|
||                                        ||
||          REMOTE VIDEO (Sam)            ||
||                           +----------+ ||
||                           | SELF-VIEW| ||
||                           | mirrored | ||
||                           +----------+ ||
||                                        ||
||                                        ||
|+----------------------------------------+|
|                                          |
| (o) You are muted                        |
|                                          |
|   [ Mute ]   [ Camera off ]  [ End call ]|
|                                          |
|[gesture bar / safe-area inset]           |
+------------------------------------------+
```

Note: the header and bottom control scrim overlay the stage in real UI; the boxed stage is schematic. In the real overlay, the remote video fills the entire screen behind the top and bottom functional ink scrims.

**Interactive labels & states**

- Top header (over safe-area top): remote display name `Sam`, call state `Connected`, elapsed timer `02:14` (tabular numerals; not a live region).
- Stage:
  - Remote camera on: remote video fills overlay (`object-fit: cover`; `--color-stage-bg` `#11100D` letterbox in both themes).
  - Remote camera off: stage replaces video with peer avatar + `Sam's camera is off`.
  - Remote video unavailable: avatar + `Sam's video is unavailable.` Audio continues.
- Self-view inset: local camera feed mirrored, 2 px border, radius 12 px, `aria-hidden`; when camera off shows `Camera off` placeholder or own avatar with label.
- `[ Mute ]`: toggle (Mic/MicOff, `aria-pressed`); label/accessible name `Mute microphone`; status line `You are muted` appears when muted; remote tile shows MicOff. Tooltip/desktop shortcut `Ctrl+Shift+M`.
- `[ Camera off ]`: toggle (Video/VideoOff, `aria-pressed` reflecting camera on; accessible name `Camera` with visible status/action label). Off stops sending video immediately; remote sees avatar. Turning on may re-request permission; denial shows toast `Camera access is blocked. Allow camera access in your device settings.` and toggle stays off.
- `[ End call ]`: large danger solid button (60 px, PhoneOff + label), accessible `End call`; ends call for both sides and closes overlay; toast `Call ended.` optional. Esc/Back ignored; only explicit buttons change call state.
- **Voice-only active call variant:** no remote video, no self-view, no camera button. Centered large remote avatar tile with speaking ring, remote name, `Connected`, timer, `You are muted` status, `[ Mute ]` and `[ End call ]` controls.
- **Reconnecting variant:** status chip `Reconnecting call...` with progress; End call stays enabled; media toggles disabled with explanation `Reconnecting call...`; after 10 s → `Call ended - connection lost.` and overlay dismisses (or shows Close).
- **Disposition variant:** centered text e.g. `Sam ended the call.` / `Call declined` / `No answer` / `Unavailable`, auto-dismissing ~1.5–2 s or `[ Close ]`.
- Camera/mic permission denial before/at call start uses the same overlay stage with an inline alert + `[ Try again ]` / `[ Continue voice only ]` (camera only) or `[ Try again ]` / `[ Close ]` (mic).

---

## 10. Friends — desktop (All)

Three-pane shell without a member list: rail 9 cols, Friends navigation 22 cols, content 60 cols (95 chars total). Android uses the same content list in the Friends tab with a horizontally scrollable tab row (`All / Online / Pending / Blocked`) and trailing `[+ Add friend]` action. Online count is 3, offline count is 1; Sam is in voice, Max is in a call.

```text
+---------+----------------------+------------------------------------------------------------+
|   (V)   | Friends              | Friends                                     [+ Add friend] |
|         |                      | [All]   [Online]   [Pending (2)]   [Blocked]               |
|[Friends]|> All                 |------------------------------------------------------------|
| [HH]    |  Online              | Online - 3                                                 |
| [DG]    |  Pending (2)         | (SA) Sam     @sam    In voice     [Call] [Video] [...]     |
| [GW]  . |  Blocked             | (JO) Jo      @jo     Online       [Call] [Video] [...]     |
|         |  Add friend          | (MA) Max     @max    In a call    [Call] [Video] [...]     |
|         |                      |                                                            |
|         |                      | Offline - 1                                                |
|         |                      | (LE) Lee     @lee    Offline - 2h [Call] [Video] [...]     |
|         |                      |                                                            |
|         |                      |                                                            |
|         |                      |                                                            |
|         |                      |                                                            |
|         |                      |                                                            |
|  [+]    |----------------------|                                                            |
|         | (AV) Alex        [*] |                                                            |
| [You]   |                      |                                                            |
+---------+----------------------+------------------------------------------------------------+
```

**Interactive labels & behavior**

- Content tabs (`role="tablist"`): `[All]` selected; `[Online]`; `[Pending (2)]` with count badge (incoming + outgoing pending; badge count is pending items); `[Blocked]`. `[+ Add friend]` primary/secondary button in the header.
- Sidebar Friends nav mirrors the tabs for quick switching (`>` selected) and lists `Add friend`. On Android the same destinations are the content tab row; the bottom `Friends` tab is the entry point.
- Friend rows: identity area (avatar + name + `@username` + presence label text) is a button opening **User profile**; trailing `[Call]` (Phone icon, `aria-label="Call Sam"`), `[Video]` (Video icon, `aria-label="Video call Sam"`), `[...]` (More menu: `View profile`, `Block...` → confirm dialog). Rows do not nest buttons.
- Call buttons are disabled (`aria-disabled`, reason in tooltip/label) when the friend is offline or already in a call, and when the local client is offline. Lee's row shows this disabled treatment; Max is in a call and would similarly be unavailable to ring (`@max is on another call.` if attempted).
- Presence is icon + text + color; `In voice` shows the speaker glyph, `In a call` the handset glyph, `Online` the filled/check dot, `Offline · Last seen 2h` only if backend provides last seen.
- `[Block...]`: confirmation dialog `Block @sam?` / `They won't be able to send you friend requests or call you. This also removes your friendship.` / `[ Cancel ]` `[ Block ]`. Blocked tab rows show `[ Unblock ]` with helper `Unblocking doesn't restore your friendship.`
- **Pending tab:** incoming `FriendRequestItem` rows show `[ Accept ]` (primary) and `[ Decline ]` (secondary), copy `Wants to be friends`; outgoing rows show Clock icon + `Request sent` and `[ Cancel request ]`. Empty: `No pending requests` / `Friend requests you send or receive will show up here.` / `[ + Add friend ]`.
- **Add friend subview:** heading `Add friend`; field label `Username`, placeholder `username`, helper `Enter their exact Vimto username.`; primary `[ Send request ]`. Success panel `Request sent to @sam.` with `[ Done ]`. Errors: `No Vimto user with that username.` / `You can't add yourself.` / `You're already friends with @sam.` / `You've already sent a request to @sam.`
- **Online empty vs no friends empty:** if friends exist but none are online, Online tab shows `No one's online right now` / `Your friends will appear here when they come online.`; no-friends state is in §13B.
- **Offline:** rows and call buttons disabled with helper; banner at top. Blocked/requests lists read from cache.
- **Profile sheet/dialog:** clicking a row opens the profile overlay (avatar, name, `@username`, presence, bio, `[ Call ]`, `[ Video call ]`, `[ Block ]`; or `[ Add friend ]` / `[ Accept ] [ Decline ]` / `[ Unblock ]` depending on relationship). No text-message/DM action exists in v1.

---

## 11. Community settings — desktop modals (Invites + Members)

Desktop dialog 760×580 px centered over scrim; Android pushes a full screen with Back and a tab row. Tabs: `Invites`, `Members`, `Channels`. Owner/admin only; ordinary members do not see the entry. The two frames below show the same dialog in its two most important tabs.

### 11A. Invites tab (invite code + rotate)

```text
+----------------------------------------------------------------------------+
| Community settings                                               [Close x] |
|----------------------------------------------------------------------------|
| [* Invites]      Members        Channels                                   |
|----------------------------------------------------------------------------|
| Hearth & Home > Invites                                                    |
|                                                                            |
| Community invite code                                                      |
| +-----------------------------------------------------------------+ [Copy] |
| |  VIMT-7K2Q-9XPD                                                 |        |
| +-----------------------------------------------------------------+        |
| Anyone with this code can join this community. Share it only with          |
| people you trust.                                                          |
|                                                                            |
| [ Rotate code ]    Rotating invalidates the current code immediately.      |
|                                                                            |
|                                                                            |
|                                                                            |
|                                                                            |
+----------------------------------------------------------------------------+
```

**Interactive labels & behavior**

- `[Copy]`: 44–48 px hit target icon button, accessible `Copy invite code`; icon swaps Copy → Check for 2 s with success subtle background; live region `Invite code copied.` Clipboard failure toast `Couldn't copy. Select the code and copy it manually.` (code remains selectable). Copy works even offline (code is local).
- `[ Rotate code ]`: danger-outline button; opens confirmation modal: `Rotate invite code?` / `The current code will stop working immediately. People who already joined stay in the community.` / `[ Cancel ]` `[ Rotate code ]`. On success the code field updates, focus returns to it, and live region/toast announces `Invite code rotated. The old code no longer works.` Old code immediately fails for non-members.
- Loading: skeleton bar in the code field, buttons disabled. Load error: inline `We couldn't load the invite code.` + `[ Try again ]`. Offline: `[ Rotate code ]` disabled with helper `You're offline. Reconnect to rotate the code.`; Copy stays enabled.

### 11B. Members tab (roles, kick, owner-only danger zone)

```text
+----------------------------------------------------------------------------+
| Community settings                                               [Close x] |
|----------------------------------------------------------------------------|
| Invites      [* Members]      Channels                                     |
|----------------------------------------------------------------------------|
| Members - 5                                    [ Search members... ]       |
|                                                                            |
| OWNER                                                                      |
| (AV) Alex (You)  @alex    [Owner]                              (locked)    |
|                                                                            |
| ADMINS                                                                     |
| (SA) Sam  @sam            [Admin]                              [More v]    |
|                                                                            |
| MEMBERS                                                                    |
| (JO) Jo   @jo             [Member]                             [More v]    |
| (MA) Max  @max            [Member]                             [More v]    |
| (LE) Lee  @lee            [Member]                             [More v]    |
|                                                                            |
| DANGER ZONE (owner only)                                                   |
| +------------------------------------------------------------------------+ |
| | [ Delete community... ]  Permanently deletes all channels, messages,   | |
| |                          and memberships. This can't be undone.        | |
| +------------------------------------------------------------------------+ |
+----------------------------------------------------------------------------+
```

**Interactive labels & behavior**

- Row anatomy: Avatar (with presence in the member list; presence line hidden in this admin tab for density, as allowed by `MemberListItem.showPresenceLine=false`), name + `(You)` if self, `@username`, role Badge with text + icon (`Owner` crown/lock, `Admin` shield, `Member` neutral). In this frame `[More v]` is an `IconButton` opening a DropdownMenu/action sheet.
- Owner viewing: admins → `Move to member`; members → `Make admin`, `Kick member...`. Owner's own row has no overflow menu; ownership transfer is out of v1. Admin viewing (not shown): only `Kick member...` on Member rows; no role changes and no actions on Owner/Admin rows. Regular members cannot open Community settings at all.
- Role actions: promotion is immediate with toast `@sam is now an admin.`; demotion opens confirm `Remove admin role from @sam?` / `[ Cancel ]` `[ Remove admin ]`, then toast `@sam is now a member.`
- Kick confirm: `Kick @jo?` / `They'll be removed from Hearth & Home and can only rejoin with a valid invite code.` / `[ Cancel ]` `[ Kick ]` (danger). On success row disappears live for everyone; toast `Kicked @jo.` Kicked user's client leaves the community and shows `You were removed from Hearth & Home.`
- Search field `[ Search members... ]` filters client-side; empty filtered result: `No members found` / `Try a different name or username.`
- `[ Delete community... ]` (owner only, inside danger-zone card with danger-subtle background) opens confirm modal: title `Delete Hearth & Home?`; body `This permanently deletes all channels, messages, and memberships in this community. This can't be undone.`; field label `Type "Hearth & Home" to confirm`; buttons `[ Cancel ]` `[ Delete community ]` (danger, disabled until exact name typed). On success settings closes, community disappears from rail/switcher, user lands in fallback community or **No communities**, toast `Deleted Hearth & Home.` The danger-zone card is absent for admins.
- Channels tab (not drawn): grouped Text/Voice channel rows with icon, name, overflow menu `Rename`, `Delete`, `Move up`, `Move down`; primary `[ + Add channel ]` opens a small dialog with type radio `Text channel` / `Voice channel` and name field. Delete confirms (`Delete #random? All messages in this channel will be permanently deleted. This can't be undone.` / voice variant: `Anyone connected will be disconnected.`). Empty: `No channels yet` / `Create a text or voice channel so your community can start talking.` / `[ + Add channel ]`.
- While kick/delete/rotate requests are in flight, destructive dialogs are non-dismissible via scrim/Esc and show busy labels; errors keep the dialog open with inline error copy (`Couldn't delete the community. Try again.` etc.).

---

## 12. Settings / Profile — desktop (Profile tab)

720×560 px dialog over scrim. Left tab rail (Profile, Account, Voice & video, Notifications & sounds) + right content. Android "You" tab shows a profile summary card then the same sections with 24 px side padding, 48 px controls, and inline profile editing. The frame shows selected Profile tab (`>` in left nav).

```text
+-----------------------------------------------------------------------------+
| Settings                                                          [Close x] |
|-----------------------------------------------------------------------------|
| > Profile            |  Profile                                             |
|   Account            |                                                      |
|   Voice & video      |  Avatar                                              |
|   Notifications      |  (AV) [Cordial*] [Ruby] [Brick] [Honey] [Pine] [Teal]|
|                      |  Alex initials - choose a color                      |
|                      |                                                      |
|                      |  Display name (required)                             |
|                      |  +------------------------------------------------+  |
|                      |  | Alex                                           |  |
|                      |  +------------------------------------------------+  |
|                      |                                                      |
|                      |  Username                                            |
|                      |  @alex                                               |
|                      |  Usernames can't be changed in this release.         |
|                      |                                                      |
|                      |  Bio (optional)                             42 / 160 |
|                      |  +------------------------------------------------+  |
|                      |  | Coffee, co-op games, and quiet weekends.       |  |
|                      |  |                                                |  |
|                      |  +------------------------------------------------+  |
|                      |  This doesn't change your username.                  |
|                      |                                                      |
|                      |  [ Save changes ]  (disabled until something changes)|
|                      |                                                      |
|                      |  App version 0.1.0 - Server: connected               |
+-----------------------------------------------------------------------------+
```

**Interactive labels & behavior**

- Left nav items are `role="tab"` (vertical tablist; Up/Down arrows, automatic activation, `aria-selected`). On Android they are a horizontally scrollable tab row (or segmented tabs) with 44 px targets. `[Close x]` closes the dialog; Esc also closes unless the profile form is dirty (then: `Discard unsaved changes?` / `[ Keep editing ]` `[ Discard ]`).
- **Profile tab:** avatar preview (96 px) + color swatch radio group `Avatar color` (`Cordial*` = selected; swatches are the tested Cordial Ink identity fills — Cordial, Ruby, Brick, Honey, Pine, Teal, plus Olive and Ink on wrap — and show a check + ring + `aria-checked`, never color alone). Display name (1–32 chars, required), Username read-only, Bio optional (≤160 chars, counter appears at ≥140; shown as `42 / 160` when typing), `[ Save changes ]` disabled until dirty + valid; saving label `Saving...`; success toast `Profile updated.`; failure inline `Couldn't save your profile. Try again.`
- **Account tab:** shows `Username: @alex` + `Usernames can't be changed in this release.`; `[ Sign out ]` opens confirm modal `Sign out of Vimto?` / `You'll need to sign in again on this device.` / `[ Cancel ]` `[ Sign out ]` (danger); signing out disconnects voice/calls, clears session, returns to Login, toast `Signed out.` `Change password` appears as a disabled placeholder row labelled `Coming in a later update` (not an active form in v1). App version + `Server: connected` / `Server: unreachable` diagnostic line (ties to Phase 0 health check) live at the bottom.
- **Voice & video tab (placeholders):** disabled-with-badge rows for `Microphone`, `Speaker`, `Camera` selects showing `System default`, each with `Coming later` badge + helper `Device selection is coming in a later update. Vimto currently uses your system defaults.` Disabled `Test microphone` and `Camera preview` placeholders. Informational copy: `Microphone access is only requested when you join a voice channel or start or accept a call.` Optional functional permission status row `Microphone: Allowed / Blocked / Not requested yet` with `[ Open settings ]` on Android when supported.
- **Notifications & sounds tab (placeholders):** explanatory card: `Vimto only notifies you while the app is open. Push notifications for closed-app messages and calls are planned for a later release.` Disabled `Coming later` rows for message sounds, message notifications, and push notifications; non-interactive status row `Incoming call ringtone: On while Vimto is open`.
- Loading skeleton for own profile; load error `We couldn't load your settings.` + `[ Try again ]`; offline disables Save and shows a read-only notice.

---

## 13. Empty states

Copy below is normative (matches `UX_SPEC.md` §6.3). All empty states center a 56–72 px icon disc, title, short body (max 40ch), and optional primary CTA. On Android the same content is full-width with 24 px side padding and 48 px full-width buttons.

### 13A. No communities (Communities content area; desktop/mobile)

```text
+--------------------------------------------------------------------+
|                                                                    |
|                              ( o )                                 |
|                                                                    |
|                         No communities yet                         |
|                                                                    |
|          Have an invite code? Join a private community             |
|                    to start chatting.                              |
|                                                                    |
|                        [ Join with code ]                          |
|                                                                    |
+--------------------------------------------------------------------+
```

- Desktop: the rail still shows `(V)`, `[Friends]`, `[+]`, `[You]`; the content column shows this empty state (sidebar may show a disabled/empty channel placeholder or be collapsed).
- Android: Communities tab shows this; the community switcher header is replaced by a simple `Vimto` header with `[+ Join]`; `[ Join with code ]` pushes the Join sheet/dialog.
- No secondary "Create a community" action exists in v1.

### 13B. No friends (Friends → All or Online, when no friends exist)

```text
+--------------------------------------------------------------------+
|  Friends                                          [+ Add friend]   |
|  [All]   [Online]   [Pending]   [Blocked]                          |
|  ------------------------------------------------------------------|
|                                                                    |
|                                                                    |
|                           ( o )                                    |
|                                                                    |
|                          No friends yet                            |
|                                                                    |
|         Add someone by their Vimto username to see when            |
|             they're online and start a call.                       |
|                                                                    |
|                         [ + Add friend ]                           |
|                                                                    |
|                                                                    |
+--------------------------------------------------------------------+
```

- If friends exist but none are online, Online tab instead shows `No one's online right now` / `Your friends will appear here when they come online.` (no Add friend CTA).
- Pending empty: `No pending requests` / `Friend requests you send or receive will show up here.` / `[ + Add friend ]`.
- Blocked empty: `No blocked users` / `People you block will appear here. They can't send you friend requests or call you.` (no CTA).

### 13C. Empty text channel

```text
+--------------------------------------------------------------------+
|  # new-channel                                    [Members]  [...] |
|  ------------------------------------------------------------------|
|                                                                    |
|                                                                    |
|               This is the start of #new-channel.                   |
|                                                                    |
|          Say hello - your first message will appear here.          |
|                                                                    |
|                                                                    |
|                                                                    |
|  ------------------------------------------------------------------|
|  [ Message #new-channel                                  ] [Send]  |
+--------------------------------------------------------------------+
```

- Empty-state icon disc (Hash) sits above the title; title uses `heading-md`/`heading-lg`, body `body-md` secondary.
- Composer is active (online) and focused on desktop after selecting a channel when the previous focus was in the composer; `[Send]` disabled until text.
- Empty voice channel variant (not drawn): `No one's here yet` / `Join voice to start talking. Your microphone stays off until you join.` / `[ Join voice ]`; icon Volume2; no permission prompt until the button is pressed.

---

## 14. Offline / reconnecting banners

### 14A. Desktop — content area excerpt (member list collapsed)

Banner appears at the top of the content area, directly below the 56 px content header, pushing content down (does not float over messages). It is persistent until connectivity returns, with `role="status"` and no focus stealing. Shown width 84 columns.

```text
+----------------------------------------------------------------------------------+
| # general                                                             [Members]  |
|----------------------------------------------------------------------------------|
| (!) You're offline — messages will be available when you reconnect.   [ Retry ]  |
|----------------------------------------------------------------------------------|
|                                                                                  |
|  (SA) Sam  10:02 AM                                                              |
|  Hello everyone! Welcome to Hearth & Home.                                       |
|                                                                                  |
|  [ cached messages visible - read-only while offline ]                           |
|                                                                                  |
|                                                                                  |
|  +----------------------------------------------------------------------------+  |
|  | Message #general  (disabled; text stays visible for scrolling/copying)     |  |
|  +----------------------------------------------------------------------------+  |
|  You're offline. Reconnect to send messages.                                     |
|                                                                                  |
+----------------------------------------------------------------------------------+
```

**Banner behavior**

- **Offline copy (normative):** `You're offline — messages will be available when you reconnect.` with WifiOff icon, warning-subtle background, warning text/icon, 44 px touch `[ Retry ]` on Android. Retry is optional and shown when a manual retry is meaningful. Banner is 40 px min height on desktop; wraps to 2 lines if the content column is narrow.
- **Reconnecting:** banner remains in the same slot and changes to spinner + `Reconnecting...` (progress indicator is static under reduced motion), with no Retry button. Use a calm warning surface, not a flashing alert.
- **Back online:** banner unmounts; toast `Back online.` for 3 s. Focus does not move.
- During offline, channel switching among cached channels is allowed; Join voice, Switch here, call buttons, friend actions, invite management, channel management, and message delete are disabled with context-specific helper/tooltips (`You're offline. Reconnect to continue.`, `You're offline. Reconnect to manage friends.`, `You're offline. Connect to the internet to join voice.`, `You're offline. Reconnect to start a call.`).
- Failed in-flight messages show as `Not sent` bubbles with `[ Retry ]` / `[ Remove ]`; Retry becomes available when back online and re-submits with an idempotency key. There is no offline send queue in v1.
- Presence in member/friend lists switches to `Presence unavailable while offline` (hollow/slashed icon, dimmed) rather than showing stale `Online` dots.
- If a stored session has no cached shell (offline first launch), show a full-screen neutral state: `You're offline` / `Messages will be available when you reconnect.` / `[ Retry ]` — never sign the user out.
- Session expiry is separate: modal `Your session has expired.` / `Sign in again to continue.` / `[ Sign in ]`.

### 14B. Android — top banner above app bar

On Android the banner sits at the top of the current screen below the status-bar safe-area inset and **above** the app bar, in document flow. It wraps to 2–3 lines; `[ Retry ]` stays 44 px and right-aligned or on its own line on very narrow screens. Shown with a connected voice mini-bar (which remains in its docked position with `Reconnecting voice...` if voice is also reconnecting).

```text
+------------------------------------------+
|[status bar / safe-area inset]            |
| (!) You're offline — messages will be    |
|     available when you reconnect.        |
|                              [ Retry ]   |
|------------------------------------------|
| [<] # general          [Members] [...]   |
|------------------------------------------|
|                                          |
| (SA) Sam  10:02 AM                       |
| Hello everyone! Welcome to Hearth & Home.|
|                                          |
| [cached messages visible - read-only]    |
|                                          |
| Sam is typing line hidden while offline  |
|+----------------------------------------+|
|| Message #general  (disabled)           ||
|+----------------------------------------+|
| You're offline. Reconnect to send        |
| messages.                                |
|------------------------------------------|
| (o) Lounge... [Reconnecting voice...]    |
|[gesture bar / safe-area inset]           |
+------------------------------------------+
```

- While voice is reconnecting, the mini-bar stays visible with `Reconnecting voice...`; Mute/Deafen are disabled and `[ Disconnect ]` remains active. If the 15 s reconnect window expires, the bar disappears and an alert offers `[ Reconnect ]` / `[ Dismiss ]` (with `You're offline.` helper if still offline).
- Active calls during a drop show `Reconnecting call...` inside the CallOverlay with `[ End call ]` enabled; after 10 s the overlay shows `Call ended — connection lost.` and dismisses (or offers Close). There is no automatic redial.
- App resume (`visibilitychange` / foreground) triggers an immediate connectivity check and refresh; if the socket was suspended, show `Reconnecting...` instead of stale online state.

---

## 15. Frame-to-spec traceability

| Wireframe | Primary UX spec sections | Key components |
|---|---|---|
| 1 Register | F-01, A3, §6.4 | TextField, Button, Modal-like auth card |
| 2 Login | F-02, A2, §6.4 | TextField, Button, banners |
| 3 Desktop main | M1, M2, F-04, F-05 | CommunityRailItem, ChannelListItem, MemberListItem, MessageItem, DateDivider, TypingIndicator, MessageComposer |
| 4 Desktop voice | F-07, M3 | VoiceParticipantTile, VoiceControlBar, EmptyState/alert states |
| 5 Android channel list | M1, §4.4 | ChannelListItem, community switcher sheet, bottom nav, Badge |
| 6 Android chat | M2, F-04, F-05 | MessageItem, tombstone, MessageComposer, TypingIndicator |
| 7 Mini-bar + sheet | F-07, §4.4 | VoiceMiniBar, BottomSheet, participant list, controls |
| 8 Incoming call | F-08, F-09, O2 | CallOverlay (incoming/outgoing ringing) |
| 9 Active video call | F-09, O2 | CallOverlay (active, camera/mute/end, reconnecting) |
| 10 Friends | F-06, F-08, F-09, M4, M5 | Tabs, FriendsListItem, FriendRequestItem, profile overlay |
| 11 Community settings | M7, §6.4 | Tabs, InviteCodeDisplay/CopyField, Modal, member rows, Badge, DropdownMenu, danger zone |
| 12 Settings/Profile | M6 | Tabs, TextField, Textarea, color swatches, Button, placeholder rows, Toast |
| 13 Empty states | §6.3, M1/M2/M3/M4 | EmptyState, MessageComposer |
| 14 Offline banners | F-10, §6.4 | ConnectionBanner, Toast, disabled composers/actions |
