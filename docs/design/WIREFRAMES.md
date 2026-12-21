# Vimto Wireframes — Modern Cordial

**Status:** Low-fidelity structural wireframes for **Vimto — Modern Cordial** with the **Concept A “Meet” V** logo. Tokens/contrast are in [`DESIGN_TOKENS.md`](./DESIGN_TOKENS.md), brand/logo rules in [`BRAND.md`](./BRAND.md), behavior in [`UX_SPEC.md`](./UX_SPEC.md), component anatomy in [`COMPONENTS.md`](./COMPONENTS.md).

These are structural ASCII frames, not pixel mockups: exact radii, tonal surfaces and the two-stroke mark are annotated. Every fenced block is uniform width. Sample community **Brawlhalla**, channels `general`, `match-clips`, `patch-notes`, `lounge`, and users SilverGoat, Kestrel and batman follow the Stitch export screens.

## Legend

| Marker | Meaning |
|---|---|
| `[Meet V]` | Concept A “Meet” V mark: rounded-square tile + two round-capped strokes meeting as a V. Sizes 92 hero / 48 auth desktop / 32 auth mobile & empty / 20 sidebar footer. |
| `Vimto` | Instrument Sans **800**, letter-spacing −0.03em wordmark. No serif, no dot over i, no droplet. Lockup gap 12–14 px. |
| `[ Label ]` | Standard control (button, tab, text action). Primary actions are carmine `#C82838` dark / `#A50423` light with white text; secondary = container-high; quiet = ghost/text. |
| `(SG)` `(KE)` `(BA)` `(BR)` | Circular avatar initials on `surface-highest` (image fills circle when URL loads); `(BR)` is the 28 px rounded-6 px community badge. SilverGoat, Kestrel, batman (self), Brawlhalla. |
| `(*)` | Carmine dot: 6 px active channel/filter dot or 8 px unread dot. Never decorative numbering. |
| `((ring))` | Speaking ring: 2 px success border with 2 px offset + visible `Speaking` label; static under reduced motion. |
| `[status bar]` / `[gesture bar]` | Android safe-area regions (`env(safe-area-inset-*)`). |
| `...` | Ellipsis shown as three dots for monospace stability; shipped UI uses `…`. |

---

## 1. Splash / restore

Full-viewport `--color-bg`; centered lockup + muted status + quiet spinner. No card, poster, seal, measure or Drop motif.

```text
+--------------------------------------------------------------+
|                                                              |
|                    [Meet V]  Vimto                           |
|            << 48px mark + 34px Instrument Sans 800 >>        |
|                                                              |
|        Private communication, without the bloat.             |
|                                                              |
|              (spinner)  Restoring your session...            |
|                                                              |
|                                                              |
|   Android: 32px mark + 26px wordmark; safe areas; no card    |
|   After 3s: "Taking longer than expected..." + [ Retry ]     |
+--------------------------------------------------------------+
```

**Tokens:** `--color-bg`; wordmark `--type-wordmark`; status/body `--type-body-sm` muted `--color-on-surface-variant`; mark `--logo-size-md` 48 px desktop / `--logo-size-sm` 32 px mobile; spinner `--color-accent` static under reduced motion. **States:** loading; slow (>3 s notice + Retry); no session → Sign In card; valid → shell; invalid → Sign In + expiry notice; offline no cache → ErrorState.

---

## 2. Auth — desktop (Sign In / Create Account)

Centered `max-w-md` card 448 px, 16 px radius, `surface-low`, 1 px hairline, 24 px padding; segmented tabs switch forms in place.

```text
+---------------------------------------------------------------------------+
|                            [Meet V]  Vimto                                |
|                    << 48px mark + 34px wordmark, 14px gap >>              |
|                             Welcome back                                  |
|                 Sign in to your communities and friends                   |
|                                                                           |
|               +--------------------------------------+                    |
|               | [ Sign In ] |     Create Account     |                    |
|               +--------------------------------------+                    |
|               << track surface, 8px radius; selected surface-highest >>   |
|                                                                           |
|               Username                                                    |
|               +--------------------------------------+                    |
|               | samuel                               |                    |
|               +--------------------------------------+                    |
|               << surface-lowest, 8px radius, 1px --color-outline >>       |
|               << focus: accent border + 2px --focus-ring, 2px offset >>   |
|                                                                           |
|               Password                       [Show]                       |
|               +--------------------------------------+                    |
|               | ................................... |                     |
|               +--------------------------------------+                    |
|                                                                           |
|               [       Sign In       ]                                     |
|               << carmine primary, white text, 8px radius, 44-48px >>      |
|                                                                           |
|               New to Vimto? Create an account with a registration code.   |
|               << quiet switch/text link; activates Create Account tab >>  |
|                                                                           |
|        Browser preview note below card (Info icon, body-sm/mono, max 46ch)|
+---------------------------------------------------------------------------+
```

```text
+-----------------------------------------------------------------------+
|                                      [Meet V]  Vimto                  |
|                                    Create your account                |
|      Vimto is invite-only. You'll need a registration code to join.   |
|                                                                       |
|                    +--------------------------------------+           |
|                   |  Sign In   |    [ Create Account ]    |           |
|                    +--------------------------------------+           |
|                                                                       |
|                               Registration code                       |
|                    +--------------------------------------+           |
|                    | VMT-XXXX-XXXX                        |           |
|                    +--------------------------------------+           |
|                << mono 12/500, uppercase display convenience >>       |
|                   Ask the person who invited you for a code.          |
|                                                                       |
|                                    Username                           |
|                    +--------------------------------------+           |
|                    | alex_v                               |           |
|                    +--------------------------------------+           |
|          3-32 chars: lowercase letters, numbers, periods, underscores.|
|                                                                       |
|                                  Display name                         |
|                    +--------------------------------------+           |
|                    | Alex                                 |           |
|                    +--------------------------------------+           |
|                                                                       |
|                     Password                       [Show]             |
|                    +--------------------------------------+           |
|                    | ................................... |            |
|                    +--------------------------------------+           |
|                                                                       |
|                [    Create Account    ]  << carmine primary >>        |
|                       Already have an account?  Sign In               |
+-----------------------------------------------------------------------+
```

**Tokens:** card `--auth-card-bg` `surface-low`, `--auth-card-radius` 16 px, `--auth-card-border` hairline, `--auth-card-pad` 24 px, flat no shadow; lockup [Meet V] 48 px + `Vimto` 34 px; tabs `surface` track / `surface-highest` selected; inputs `surface-lowest` 8 px radius + `--color-border-control`; primary `--color-primary` white text; errors `--color-error` icon + text. **Switch:** tabs swap forms; "Already yours? Log in instead" switches to Sign In with username prefilled; 201 auto sign-in success enters shell, fallback shows Sign In tab with "Account created. Sign in to continue."

---

## 3. Auth — mobile

Same column without card chrome: `--color-bg`, 16 px side padding + safe areas, 32 px mark + 26 px wordmark (12 px gap), 48 px inputs/buttons, 16 px input text.

```text
+-------------------------------------------------------------+
|[status bar / safe-area inset]                               |
|                                                             |
|              [Meet V]  Vimto                                |
|               Welcome back                                  |
|     Sign in to your communities and friends                 |
|                                                             |
|  [ Sign In ] |      Create Account                          |
|  << segmented track: 8px radius, selected surface-highest >>|
|                                                             |
|  Username                                                   |
|  +----------------------------------------+                 |
|  | samuel                                 |                 |
|  +----------------------------------------+                 |
|                                                             |
|  Password                        [Show]                     |
|  +----------------------------------------+                 |
|  | .................................... |                   |
|  +----------------------------------------+                 |
|                                                             |
|  [               Sign In                ]                   |
|  << full-width 48px carmine primary >>                      |
|                                                             |
|  New to Vimto?                                              |
|  Create an account with a registration code.                |
|                                                             |
|  [gesture bar / safe-area inset]                            |
+-------------------------------------------------------------+
```

Create Account tab adds mono Registration code above Username; helpers/helper copy identical to desktop; vertical scroll only; no dead controls. Browser preview note below form when non-Tauri.

---

## 4. Workspace / Chat — desktop

Single 256 px sidebar + flexible main canvas; centered `max-w-3xl` stream; no server icon rail, no right member column, no `#` hash title prefix, no numbering.

```text
+------------------------------------------------------------------------------------------+
| [BR] Brawlhalla  v       |  general                     (SG)(KE)(BA) 4   [Search ⌘K]     |
|      Friends             |  Matchmaking, custom lobbies, and daily sets                  |
| << switcher; Friends >>  |  =========================================================    |
| ----------------------   |                                                               |
| (*) general              |             +-------------------------------------------+     |
| << active + dot >>       |             | (SG) SilverGoat                    18:04 |      |
| match-clips        (*)   |             | 2v2 customs room is open if anyone        |     |
| << unread + label >>     |             | wants to warm up before ranked. Room      |     |
| patch-notes              |             | code is 482-910.                          |     |
|                          |             +-------------------------------------------+     |
| (mic) lounge      2      |             | (KE) Kestrel                       18:07 |      |
| << voice + count >>      |             | Hopping into lounge voice now. Give me    |     |
|                          |             | two minutes to plug in my controller.     |     |
| ----------------------   |             +-------------------------------------------+     |
| +--------------------+   |             | (BA) batman                        18:12 |      |
| | (*) lounge         |   |             | Joining right after this match finishes.  |     |
| |     2 in room      |   |             | Save a slot for Mako too.                 |     |
| | (SG)(KE)   [Join]  |   |             +-------------------------------------------+     |
| +--------------------+   |             << 32px avatar, 12px gap, neutral name,           |
| << On Air card >>        |                mono time 12/500, body 15/22 >>                |
|                          |             << flat row, no bubble >>                         |
| (BA) batman [Meet V]Vimto|                                                               |
| << self row >>           |             +-------------------------------------------+     |
|                          |             | Write a message...                        |     |
|                          |             |                                           |     |
|                          |             | [working tools only]            [ Send ]  |     |
|                          |             +-------------------------------------------+     |
|                          |             << composer 12px radius, surface-low, hairline;   |
|                          |                Send carmine >>                                |
+------------------------------------------------------------------------------------------+
```

**Annotations:** sidebar 256 px (`--sidebar-w`), `surface-low`, right hairline, 12 px pad; rows 36 px desktop / 44 px touch, 8 px radius; active dot 6 px carmine + `label` 14/600; unread dot 8 px; On Air card `surface-high`, 12 px radius, success dot + `2 in room` mono, overlapping 24 px avatars, carmine `Join`; footer 28 px avatar + username + 20 px [Meet V] + 15 px `Vimto`. Header 24 px x-pad / 16 px y-pad, bottom hairline; title `title-lg` 18/24 600, topic `body-sm` muted; member pill opens dialog (no permanent right column); Search trigger ships only when search is implemented (⌘K reserved). Stream `max-w-3xl` 768 px, 24 px pad, 16 px message gap; flat rows no bubbles/cards. Composer card `surface-low`, 12 px radius, hairline, 12 px pad; `Send` carmine 8 px radius. No Drop/Measure/Seal/numbering/stamps.

**States:** loading static skeleton rows; empty channel centered Lucide icon + title/body + active composer; failed send `Not sent` + Retry/Remove; offline strip + disabled composer; tombstone muted text + Trash2; typing 3 muted dots + caption; new-messages floating pill; member dialog grouped Owner/Admin/Member.

---

## 5. Chat — mobile

56 px top bar + safe areas; full-width stream with 16 px padding; voice strip above composer when a room is active; composer docked above keyboard.

```text
+----------------------------------------------------+
|[status bar / safe-area inset]                      |
| [=]  general          (SG)(KE) 4   [Q]             |
|      Brawlhalla                                    |
|==========================================          |
| (SG) SilverGoat                  18:04             |
| 2v2 customs room is open if anyone                 |
| wants to warm up before ranked. Room               |
| code is 482-910.                                   |
|                                                    |
| (KE) Kestrel                     18:07             |
| Hopping into lounge voice now. Give                |
| me two minutes to plug in controller.              |
|                                                    |
| (BA) batman                      18:12             |
| Joining right after this match                     |
| finishes. Save a slot for Mako too.                |
|                                                    |
|------------------------------------------          |
| (*) lounge - 2 in room           Join              |
| << 44px strip: success dot, body-sm, Join accent >>|
|------------------------------------------          |
| Write a message...                                 |
| [tools]                      [ Send ]              |
| << composer 12px radius, surface-low, hairline >>  |
|[gesture bar / safe-area inset]                     |
+----------------------------------------------------+
```

Tap `[=]` opens sidebar drawer; member pill opens member sheet; long-press or visible More opens action BottomSheet; timestamps always visible; Back pops.

---

## 6. Friends — desktop

Single 256 px sidebar swaps to text filters; centered Friends canvas (`max-w-3xl` mock / `max-w-4xl` target); Add-by-username card + hairline-divided rows.

```text
+----------------------------------------------------------------------------------------+
| [BR] Brawlhalla          |  Online                                                     |
| << switcher >>           |  2 friends available right now                              |
| ----------------------   |  ====================================================       |
| People            4      |                                                             |
| (*) Online        2      |  +--------------------------------------------------+       |
| << active + dot >>       |  | Add by username                                  |       |
| Requests       [1]       |  | Send a friend request using their Vimto handle.  |       |
| << count pill >>         |  |                                                  |       |
| Blocked                  |  | [ @username              ]  [ Add Friend ]       |       |
|                          |  +--------------------------------------------------+       |
|                          |  << card surface-low, 12px radius, hairline, 16-24px >>     |
|                          |                                                             |
|                          |  ----------------------------------------------------       |
|                          |  (SG)+ (SG) SilverGoat @silvergoat  Voice Video Remove      |
|                          |         In lounge                                           |
|                          |  ----------------------------------------------------       |
|                          |  (KE)+ (KE) Kestrel    @kestrel    Voice Video Remove       |
| (BA) batman [Meet V]Vimto|         Online                                              |
|                          |                                                             |
|                          |  << 36px avatar + 10px success presence dot w/ 2px cutout   |
|                          |     ring; name title-md neutral + mono handle; quiet text   |
|                          |     actions label 14/600; Remove hover --color-error >>     |
+----------------------------------------------------------------------------------------+
```

**Annotations:** sidebar filters People / Online / Requests (carmine count pill) / Blocked; rows 36 px desktop / 44 touch, 8 px radius, active `surface-highest` + carmine 6 px dot + `label`. Add card `surface-low`, 12 px radius, hairline; input `surface-lowest` 8 px radius, outline border, mono `@username`; `Add Friend` carmine 8 px radius. Friend rows hairline-divided, 12 px y-pad, 36 px avatars + success dot, name `title-md` neutral + mono `@username`, status `body-sm` muted; quiet `Voice`/`Video`/`Remove` text buttons (`Remove` hover `--color-error`). No role-coloured names, no per-row cards.

**States:** loading skeleton rows; empty copy per UX_SPEC §6.3; Add success panel `Request sent to @username.` + `Done`, inline errors; incoming request `Accept` / `Decline`; outgoing `Pending` pill + `Cancel request`; offline read-only; blocked `Unblock`.

---

## 7. Friends — mobile

56 px top bar `Friends`; underline filter strip; compact Add card; flat divided rows with quiet `Voice` / `Video` actions.

```text
+-------------------------------------------------------------+
|[status bar / safe-area inset]                               |
| [=]  Friends                                                |
|==========================================                   |
| People   [Online]  Requests  Blocked                        |
|           ========  << 2px carmine underline >>             |
|------------------------------------------                   |
| Add by username                                             |
| [ @username             ]   [ Add ]                         |
| << compact Add: accessible name Add Friend >>               |
|------------------------------------------                   |
| (SG)+ (SG) SilverGoat  @silvergoat                          |
|        Voice    Video                                       |
|------------------------------------------                   |
| (KE)+ (KE) Kestrel     @kestrel                             |
|        Voice    Video                                       |
| << 36px avatar + success dot; name title-md; mono handle;   |
|    actions 44px targets; identity tap opens profile sheet >>|
|[gesture bar / safe-area inset]                              |
+-------------------------------------------------------------+
```

---

## 8. Voice room — desktop (roster sidebar + stage)

Connected/viewing room: 256 px roster sidebar replaces channel sidebar; main stage is the voice canvas; quiet controls at bottom; carmine `Leave`.

```text
+----------------------------------------------------------------------------------------+
| (*) lounge  00:14:32     |   +-----------------------------------------+               |
| << dot + timer >>        |   | (SG)  Speaking                          |               |
| ----------------------   |   | SilverGoat                              |               |
| +--------------------+   |   +-----------------------------------------+               |
| | (SG) Speaking      |   |   +-----------------------------------------+               |
| | SilverGoat ((ring))|   |   | (KE)  Listening                         |               |
| +--------------------+   |   | Kestrel                                 |               |
| << active row, avatar,   |   +-----------------------------------------+               |
|    2px ring, slow pulse  |   +-----------------------------------------+               |
|    while speaking >>     |   | (BA)  Muted                             |               |
|   (KE) Listening         |   | batman                                  |               |
|   Kestrel                |   +-----------------------------------------+               |
|                          |                                                             |
|   (BA) Muted             |   << 40px avatars; status body-sm;                          |
|   batman  << Muted >>    |      Muted = MicOff + label >>                              |
|                          |                                                             |
| +--------------------+   |   Join to talk. Your microphone is only used while          |
| | Mute   Deafen      |   |   you're connected.                                         |
| |       [ Leave ]    |   |                                                             |
| +--------------------+   |   [ Join Lounge ]  << carmine primary; or [ Switch here ] >>|
| << Leave carmine >>      |   Connected view: controls/status replace CTA.              |
|                          |   No ON AIR tally/measure; footer = On Air card.            |
+----------------------------------------------------------------------------------------+
```

**Annotations:** roster sidebar 256 px (`--voice-roster-w`), `#191918`, right hairline; header success dot + name `title-md` + timer `mono` 12/500 tabular; 40 px avatars; speaking ring 2 px `--color-success` + 2 px offset + label + slow pulse only while speaking; `Muted` error text + MicOff icon + text label; controls box `surface-high` 12 px radius hairline with 36–44 px ghost Mute/Deafen and carmine `Leave` 8 px radius. Stage CTA **Join Lounge** (or **Join {room}**) / **Switch here**; connected stage shows avatar/status `Connected · 02:14` + speaking label; empty state title "No one's here yet" + body + `Join Lounge`. No ON AIR tally/measure/seal; On Air card is the sidebar presence on other screens.

---

## 9. Voice — mobile connected + browsing mini-bar

### 9A. Voice room connected

```text
+-----------------------------------------------------------+
|[status bar / safe-area inset]                             |
| (*) lounge  00:14:32      [Leave]                         |
|==========================================                 |
| +--------------------------------------+                  |
| | (SG) ((ring))  SilverGoat            |                  |
| |                Speaking              |                  |
| +--------------------------------------+                  |
| << card surface-low, 12px radius, hairline, 40px avatar >>|
| +--------------------------------------+                  |
| | (KE)           Kestrel               |                  |
| |                Listening             |                  |
| +--------------------------------------+                  |
| +--------------------------------------+                  |
| | (BA)           batman                |                  |
| |                Muted                 |                  |
| +--------------------------------------+                  |
|==========================================                 |
| [Mute]     [Deafen]    [  Leave  ]                        |
| << 44px circular controls + carmine pill >>               |
|[gesture bar / safe-area inset]                            |
+-----------------------------------------------------------+
```

### 9B. Browsing another screen with mini-bar

```text
+--------------------------------------------------+
|[status bar / safe-area inset]                    |
| [=]  general          (SG)(KE) 4  [Q]            |
|      Brawlhalla                                  |
|==========================================        |
| ... message stream continues ...                 |
|                                                  |
|------------------------------------------        |
| (*) lounge - 2 in room          [Join]           |
| or connected:                                    |
| (mic) lounge - 2 in room [Mute][Leave]           |
| << 44-56px strip above safe edge; left expand >> |
| Write a message...                               |
| [tools]                     [ Send ]             |
| << composer 12px radius, surface-low, hairline >>|
|[gesture bar / safe-area inset]                   |
+--------------------------------------------------+
```

Mini-bar: 44–56 px, `surface-low`, top hairline; success dot + `lounge · 2 in room` body-sm; 44 px Mute/Deafen/Leave buttons with accessible names; left 60% button opens expanded sheet with participant rows + large controls; Back/Esc closes without leaving. Reconnecting: spinner + `Reconnecting voice…`, Mute/Deafen disabled, Leave active.

---

## 10. Incoming / outgoing call overlays

### 10A. Incoming call

```text
+-------------------------------------------------------------+
|                                                             |
|                 (SG)   << 112px avatar, slow success ring >>|
|                                                             |
|                      SilverGoat                             |
|                       @silvergoat                           |
|                                                             |
|                  Incoming video call                        |
|                                                             |
|         [ Decline ]            [ Accept ]                   |
|    << danger PhoneOff >>   << carmine Phone/Video >>        |
|                                                             |
|  Calls ring only while Vimto is open. 30 s timeout.         |
+-------------------------------------------------------------+
```

### 10B. Outgoing ringing / connecting

```text
+----------------------------------------------------------+
|                                                          |
|                 (SG)   << 112px avatar, static >>        |
|                                                          |
|                      SilverGoat                          |
|                     @silvergoat                          |
|                                                          |
|                  Calling SilverGoat...                   |
|                (spinner)  Ringing...                     |
|                                                          |
|                     [ Cancel ]                           |
|           << secondary neutral, PhoneOff icon >>         |
|                                                          |
|              30 s timeout -> No answer                   |
+----------------------------------------------------------+
```

**Annotations:** full-viewport dark stage `#111110` both themes; optional centered card `#191918` 16 px radius hairline (max 560 px); avatar 112 px (`--call-avatar-lg`, Instrument Sans 700 32 px initials); name `headline`/`title-lg` stage text, `@username` mono stage-secondary; buttons ≥48 px side-by-side (stack Accept above Decline below 320 px if <120 px each): Decline = danger (dark `#93000A`/`#FFDAD6`, light `#BA1A1A`/white, PhoneOff + label), Accept = carmine primary (Phone/Video + label). Outgoing Cancel = secondary neutral PhoneOff; Esc/Back cancels outgoing, ignored for incoming/active; 30 s timeout; no close X, no scrim dismiss. Connecting: `Connecting...` + spinner + carmine `End Call`; media controls hidden until ready.

---

## 11. Active voice call overlay

```text
+--------------------------------------------------------------+
|                                                              |
|                 (SG)  (( success ring ))                     |
|            << 112-160px avatar; static ring reduced motion >>|
|                                                              |
|                      SilverGoat                              |
|                 Connected · 02:14                            |
|                     Speaking                                 |
|                                                              |
|      (mic) [Mute]          [ End Call ]                      |
|     << 44px circular       << carmine pill 44-48px >>        |
|        stage control >>                                      |
|                                                              |
|            You are muted  << shown only when muted >>        |
+--------------------------------------------------------------+
```

**Annotations:** stage `#111110`; circular Mute control 44 px `surface-high`, hover `surface-highest`, aria-pressed + stable name "Mute microphone", neutral pressed surface (never error/carmine); `End Call` carmine pill white text, PhoneOff + label (compact mobile `End`, accessible name "End Call"); no camera control; live region announces Connected/You are muted; timer not announced each second. Reconnecting adds `Reconnecting call...` + neutral progress, disables Mute, End Call stays active; 10 s then ended(connection-lost).

---

## 12. Active video call overlay — desktop

```text
+----------------------------------------------------------------------------------------+
| SilverGoat   1:1 Call · 04:18                       [ HD Video ]                       |
| << title-lg + mono timer + status pill; neutral scrim over media >>                    |
| +------------------------------------------------------------+                         |
| |                  REMOTE VIDEO (full-bleed)                 |                         |
| |                                          +---------------+ |                         |
| |                                          | SELF-VIEW PiP | |                         |
| |                                          | (BA) You      | |                         |
| |                                          | mirrored      | |                         |
| |                                          +---------------+ |                         |
| +------------------------------------------------------------+                         |
|  Camera off · Speaking  << remote camera-off = 112px avatar >>                         |
|                                                                                        |
|          +----------------------------------------+                                    |
|          | (mic)  (cam)   [ End Call ]            |                                    |
|          +----------------------------------------+                                    |
| << bar: surface-low, hairline, full radius; 44px circular controls; carmine End Call >>|
+----------------------------------------------------------------------------------------+
```

**Annotations:** remote video fills viewport over `#111110`; remote camera off shows 112 px avatar + `{Name}'s camera is off` on `#191918`; header + bottom control bar sit on a functional neutral ink scrim (never coloured/blurred). PiP 192 px desktop / 120 px mobile (aspect 3/4 mobile), `surface-high`, hairline, 12 px radius, `aria-hidden`, shows local video or `Camera off`/`You`. Controls: Mute, Camera (neutral 44 px circular, aria-pressed, visible/accessible `Camera off` when off), carmine `End Call` (mobile `End`, accessible name "End Call"). `HD Video` pill = surface-low/hairline, full radius, mono 12/500. No Drop/ON AIR tally/Measure.

---

## 13. Community settings — desktop dialog

Dialog 720 px (`--layout-dialog-lg`), `surface-low`, 16 px radius, hairline, scrim; underline tabs General / Invites / Members / Channels; mobile pushed screen with Back + tabs.

```text
+----------------------------------------------------------------------+
| [BR] Brawlhalla - Community settings                    [ X ]        |
|---------------------------------------------------------------       |
|  General    [* Invites]      Members      Channels                   |
|             ===========  << 2px carmine underline >>                 |
|---------------------------------------------------------------       |
|                                                                      |
|  Community invite code                                               |
|  +-----------------------------------------------+  [ Copy ]         |
|  | VIMT-7K2Q-9XPD                               |  << mono >>        |
|  +-----------------------------------------------+                   |
|  Anyone with this code can join this community. Share it only with   |
|  people you trust.                                                   |
|                                                                      |
|  [ Rotate code ]  << error-tonal/ghost, RotateCw + label >>          |
|  Rotating invalidates the current code immediately.                  |
|                                                                      |
|  General  : read-only summary (badge, name, member count, owner).    |
|  Members  : grouped Owner/Admins/Members; role pills; overflow menu; |
|             owner-only Danger zone flat error-outlined block;        |
|             [ Delete community ] confirm requires exact name.        |
|  Channels : Text/Voice rows; Rename/Delete/Move up/down;             |
|             [ Add channel ]; delete confirm copy per UX_SPEC.        |
|                                     [ Close ]                        |
+----------------------------------------------------------------------+
```

**Tokens:** dialog `--dialog-bg` surface-low 16 px radius hairline; `--color-scrim` dark `rgba(0,0,0,.64)` / light `rgba(33,32,28,.36)`, no blur/shadow; underline tabs 2 px carmine; invite code box 12 px radius hairline/control border, `--type-mono`; Copy IconButton with Copy→Check 2 s + live region; danger confirm uses `danger` button with icon + explicit verb and initial focus Cancel; danger zone flat block not nested cards; role pills neutral text + lock/shield; overflow Menu actions; focus trap; Esc cancels. Copy/roles/confirmations per UX_SPEC §M7.

---

## 14. Profile dialog / Settings → Profile

Dialog 720×560 px max (`--layout-dialog-lg`, 16 px radius, hairline, flat); same fields/behavior as Phase 1 Profile card; mobile pushed sheet/screen.

```text
+-------------------------------------------------------------------+
| Settings                                              [ X ]       |
|-------------------------------------------------------------      |
| > Profile         |  Profile                                      |
|   Account         |  Signed in as @batman. Usernames can't be     |
|   Voice & video   |  changed in this release.                     |
|   Notifications   |  (BA)  << 40-48px circular avatar preview >>  |
|                   |  -----------------------------------------    |
|                   |  Display name (required)                      |
|                   |  [ batman                                ]    |
|                   |  The name shown in chats.                     |
|                   |                                               |
|                   |  Bio                           32 / 280       |
|                   |  +-------------------------------------+      |
|                   |  | Coffee, co-op games, quiet weekends.|      |
|                   |  +-------------------------------------+      |
|                   |  Optional. A short note about you.            |
|                   |                                               |
|                   |  Avatar URL                                   |
|                   |  [ https://example.com/batman.png        ]    |
|                   |  Optional. A direct image link (http or       |
|                   |  https, up to 512 characters).                |
|                   |                                               |
|                   |  (ok) Profile updated.  << role=status band >>|
|                   |  [ Save changes ]    [ Discard changes ]      |
+-------------------------------------------------------------------+
```

**Annotations:** dialog `surface-low`, 16 px radius, hairline, scrim; tabs are underline/text; inputs `surface-lowest` 8 px radius with outline border, focus accent border + 2 px ring; Bio counter always visible mono `n / 280`; Save carmine primary (`Saving changes…`, disabled until dirty+valid), Discard ghost/secondary; success inline `Profile updated.` (Check + `--color-success-text` on `surface-high` hairline, `role="status"`, not toast); no colour picker/swatches; future Voice & video and Notifications tabs show disabled placeholders with `Coming later` pills; no seal/numbering/stamp.

---

## 15. Phase 1 authenticated placeholder shell (shipped behavior, Modern Cordial restyle)

Masthead + two flat `surface-low` cards + colophon health line; no seal/measure/drop/numbering/stamp.

```text
+--------------------------------------------------------------------------+
| [Meet V] Vimto                    (BA) batman  @batman  [ Sign out ]     |
| << masthead: 20-32px mark + Instrument Sans 800 wordmark; 40px avatar >> |
| ====================================================================     |
| +-------------------------------+   +-------------------------------+    |
| | You're in                     |   | Profile                       |    |
| | Your account is ready, batman.|   | Signed in as @batman.         |    |
| | Communities, text channels,   |   | Usernames can't be changed    |    |
| | and voice are arriving in     |   | in this release.              |    |
| | later phases - nothing to     |   | ----------------------------- |    |
| | join or send yet.             |   | Display name (required)       |    |
| | ----------------------------- |   | [ batman                    ] |    |
| | Communities   [ Coming later ]|   | The name shown in chats.      |    |
| | ----------------------------- |   | Bio                  0 / 280  |    |
| | Messaging     [ Coming later ]|   | [ Tell people a little about ] |   |
| | ----------------------------- |   | [ yourself.                 ] |    |
| | Voice         [ Coming later ]|   | Optional. A short note...     |    |
| | ----------------------------- |   | Avatar URL                    |    |
| | << flat cards 12px radius,    |   | [ https://...               ] |    |
| |    hairline; no motif >>      |   | [ Save changes ] [ Discard ]  |    |
| +-------------------------------+   +-------------------------------+    |
| ====================================================================     |
| Server: (ok) connected  vimto-api 0.1.0   << mono + icon, hairline >>    |
| Browser preview: session is memory-only << body-sm muted + Info icon >>  |
+--------------------------------------------------------------------------+
```

**Annotations:** two `surface-low` cards, 12 px radius, hairline; labels Instrument Sans, no numbering, no seals/Drop/Measure, no stamps/print shadows; `Coming later` quiet neutral pills (text + icon); masthead Sign out error-tonal/ghost button with LogOut icon, direct no confirmation dialog in Phase 1; footer server line `Server: checking…`/`connected` + version/`unreachable` + `Retry` ghost; memory-only note below masthead in `body-sm` muted with Info icon (hidden in Tauri). Phase 1 profile fields/behavior per UX_SPEC §1.2.

---

## 16. Empty / error / offline states

### 16A. Empty state (Friends example)

```text
+-------------------------------------------------------------+
|                                                             |
|                 [ Lucide Users/UserPlus 28-32px ]           |
|              << quiet surface-low/high enclosure or plain >>|
|                                                             |
|                      No friends yet                         |
|        Add someone by their Vimto username to see when      |
|            they're online and start a call.                 |
|                                                             |
|                   [ Add Friend ]                            |
|                << carmine primary, 8px radius >>            |
|                                                             |
+-------------------------------------------------------------+
```

Same anatomy for: No communities yet → **Join with code**; No channels yet → no CTA; Empty channel → "This is the start of #general." / body, composer active, no CTA; Empty voice room → "No one's here yet" / body / **Join Lounge**; No one's online right now → no CTA; No pending requests → **Add Friend**; No blocked users → no CTA. Title `title-lg`/`title-md`, body `body-sm` muted; mobile actions full-width 48 px stacked. No seal/motif/folio/numbering.

### 16B. Desktop offline banner + cached stream

```text
+----------------------------------------------------------------------------+
| general                              << title-lg, no # prefix >>           |
| ================================================================           |
| (!) You're offline - messages will be available when you reconnect. [Retry]|
| << flat strip surface-low, hairline, warning icon --color-warning-text >>  |
| ================================================================           |
|                                                                            |
| (SG) SilverGoat                                        18:04               |
| 2v2 customs room is open if anyone wants to warm up before ranked.         |
|                                                                            |
| You're offline. Reconnect to send messages.                                |
| +--------------------------------------------------------------+           |
| | Write a message... (disabled; surface-variant, muted)        |           |
| +--------------------------------------------------------------+           |
| << cached rows readable; presence dots dimmed/hollow with label >>         |
+----------------------------------------------------------------------------+
```

### 16C. Mobile offline strip

```text
+--------------------------------------------+
|[status bar / safe-area inset]              |
| (!) You're offline            [Retry]      |
| messages will be available when            |
| you reconnect                              |
|==========================================  |
| [=]  general         (SG)(KE) 4  [Q]       |
|      Brawlhalla                            |
|------------------------------------------  |
| (SG) SilverGoat                 18:04      |
| 2v2 customs room is open if anyone wants   |
| to warm up before ranked.                  |
|                                            |
| You're offline. Reconnect to send messages.|
| [disabled composer surface-variant]        |
|[gesture bar / safe-area inset]             |
+--------------------------------------------+
```

### 16D. Full-screen ErrorState / offline launch

```text
+---------------------------------------------------------------+
|                                                               |
|               [ Lucide WifiOff / TriangleAlert ]              |
|                                                               |
|                        You're offline                         |
|        Messages will be available when you reconnect.         |
|                                                               |
|                       [ Retry ]                               |
|                                                               |
| << canvas only; title title-lg, body body-sm muted, secondary/|
|    primary button; role=alert only when immediate; no card >> |
+---------------------------------------------------------------+
```

**Behaviour:** offline banner exact copy `You're offline — messages will be available when you reconnect.`; reconnecting shows `Reconnecting…` + neutral spinner (static reduced motion), no Retry; back online banner unmounts + toast `Back online.` 3 s; session expired = Dialog `Your session has expired.` / `Sign in again to continue.` / **Sign In**; offline disables composer/join/call/friend/invite/channel actions with context-specific helpers from UX_SPEC §6.4; failed send row `Not sent` + Retry/Remove; no offline outbox in v1; skeletons static tonal blocks, no shimmer.

---

## 17. Visual token quick reference

| Element | Modern Cordial rule |
|---|---|
| Canvas / sidebar / cards | `--color-bg` `#111110`; `--sidebar-bg` `#191918`; card `surface-low` `#191918`, 12 px radius, hairline `#2E2E2B`; no shadows |
| Primary action | `--color-primary` `#C82838` dark / `#A50423` light, white text, 8 px radius, label 14/20 600 |
| Text accent/links | `--color-accent` `#FFB3B1` dark (11.10:1) / `#A50423` light (7.81:1); never `#C82838` body text on dark |
| Focus | 2 px `--color-focus-ring` (`#FFB3B1` dark / `#A50423` light) with 2 px offset + input accent border |
| Type | Instrument Sans for display, titles, body, labels and the 800 wordmark; JetBrains Mono 12/500 only for time, @handle, counts, codes, ⌘K; no serif/display face |
| Logo | `[Meet V]` rounded tile + two meeting strokes (92/48/32/20 px) + `Vimto` Instrument Sans 800 −0.03em; 12–14 px lockup gap; no droplet/dot/seal |
| Dots | 6 px active channel/filter carmine dot; 8 px unread dot + accessible "Unread"; 10 px success presence dot with 2 px cutout ring |
| States | Hover surface-high; active/selected surface-highest; focus ring always visible; touch ≥44 px; reduced motion removes transforms/pulses/shimmer |

**Authority:** every token named here exists in `DESIGN_TOKENS.md`; logo geometry/clear space in `BRAND.md` and `DESIGN_TOKENS.md` §3.3; behavior in `UX_SPEC.md`; component anatomy in `COMPONENTS.md`. The Stitch export is the source of truth where this file is silent.