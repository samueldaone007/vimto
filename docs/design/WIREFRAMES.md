# Vimto Wireframes

**Status:** Cordial Press signature-system wireframes. Phase 1 behavior is implemented in `apps/desktop`; the Cordial Press visual restyle and icons are the next frontend pass. Future-phase frames are forward designs, not claims about current code.
**Related:** [BRAND.md](./BRAND.md) (signature concept + motif SVG geometry), [DESIGN_TOKENS.md](./DESIGN_TOKENS.md) (authoritative tokens), [UX_SPEC.md](./UX_SPEC.md), [COMPONENTS.md](./COMPONENTS.md).

These are structural, low-fidelity ASCII wireframes, not pixel mockups. ASCII cannot draw the hard offset print shadow, so stamped controls use double brackets and annotations. Exact colours, fonts, dimensions, focus rings and contrast pairs are in DESIGN_TOKENS.md, and every CSS variable referenced here exists there.

## Legend and Cordial Press markers

| Marker | Meaning |
|---|---|
| `[[ Label ]]` | **Stamped control** (Cordial Press): 4 px radius, 1.5 px ink outline, hard print shadow (3 px 3 px 0), 90 ms press. Double brackets are annotation only. |
| `[ Label ]` | Quiet control: ghost button, underlined switch link, icon button or tab. |
| `(*)` | **CordialDrop** position: wordmark tittle, 8 px unread marker, registration-code prefix, seal centre, folio lead. Never a presence dot. |
| `|||||` | **CordialMeasure** position: five-tick voice/Splash meter (honey ticks); typing uses three small Drops. |
| `( Seal )` / `SEAL` | **CordialSeal** position: circular ink-ring seal with Drop + Measure. |
| `<< ... >>` | Layout/motif annotation, not UI text. |
| `01`, `02` before labels/rows | Real ordering index in Azeret Mono (`aria-hidden` when adjacent text names the item). |
| `#` / `~` | Text channel / voice channel (Lucide Hash / Volume2 in real UI). |
| `(AV)`, `(SA)` ... | Initials monogram on Cordial fill (or profile image): (AV)=Alex, (SA)=Sam, (JO)=Jo, (MA)=Max, (LE)=Lee, (HH)=Hearth & Home. |
| `[status bar]`, `[gesture bar]` | Android safe-area regions (`env(safe-area-inset-*)`). |
| `@`, `~`, `-` in compact lists | ASCII presence shorthand only: Online, In voice, Offline. Real UI uses icon + text label. |
| `...` | Ellipsis stabilised as three dots; shipped UI uses U+2026. |

### Implementation status (Phase 1)

- **Shipped behavior (apps/desktop):** Splash/restore, restore-failed, Login, Register (case-insensitive registration code shown uppercase as convenience; usernames 3-32 `[a-z0-9_.]`; 201 auto-signs in with the same credentials, Login fallback notice "Account created. Sign in to continue."), and the authenticated placeholder shell. Labels are **Sign in** / Signing in..., **Create account** / Creating account..., switch links **Create an account with a registration code.** and **Sign in**.
- **Phase 1 shell behavior:** masthead user block (avatar image or Cordial monogram, display name, `@username`) with a direct tonal-vermilion **Sign out** stamp (no confirmation dialog yet); welcome leaf "You're in" with numbered rows Communities / Messaging / Voice marked Coming later; compact Profile slip (Display name, Bio with `n / 280` counter, Avatar URL; Save changes sends only changed fields and null clears; Discard changes; inline role=status alert "Profile updated."); colophon footer server line with Retry; browser-preview memory-only session note. No avatar color picker.
- **Cordial Press restyle target:** frontend applies this signature system: wordmark with Drop tittle, poster + invitation slip auth, ruled numbered fields, code stamp box, stamp buttons, seal/motif placement, hard print shadows and Azeret Mono meta roles. All field behavior, focus rules, labels and copy stay as implemented.
- **Not yet implemented (future frames):** communities/rail/sidebar, messaging, Friends, voice/calls, community settings, full tabbed Settings dialog, runtime empty/offline states. Sections §5-§17 are forward designs.

---

## 1. Splash / restore (Phase 1 restyle)

Shared desktop and Android composition. Canvas + measure grid; motifs are decorative except the status text.

```text
+----------------------------------------------------------+
|  : : : : : : : measure grid (32px rules) : : : : : : : : |
|                                                          |
|                         .-------------.                  |
|                        /               \                 |
|                       |      (*)        |                |
|                       |     |||||       |                |
|                        \               /                 |
|                         '-------------'                  |
|                                                          |
|                          V (*) m t o                     |
|                            |                             |
|                      Drop tittle                         |
|                                                          |
|               Private communication,                     |
|                 without the bloat.                       |
|                                                          |
|             [|] RESTORING YOUR SESSION   |||             |
|                                                          |
|       PRIVATE CORDIAL  -  SMALL CIRCLE  -  EST. 2026     |
|                                                          |
|  : : : : : : : : : : : : : : : : : : : : : : : : : : :   |
+----------------------------------------------------------+
```

**Motif placement:** Seal md = 1.5 px ink ring + inner rule + CordialDrop (36% diameter) + honey Measure (22x16) below; wordmark = Fraunces `Vımto` with CordialDrop tittle; status = Azeret Mono overline + honey Measure loader (static three ticks under reduced motion); folio = Azeret Mono overline muted. Canvas + measure grid only; no card.

**States:** loading (one 360 ms seal settle; Measure ticks animate at 1100 ms, static under reduced motion); after 3 s shows a stamped notice "Taking longer than expected..." with `[[ Retry ]]`; no session -> Login; valid session -> Phase 1 shell or future Main; invalid -> Login with expiry notice; offline/no cache -> stamped offline slip (future).

---

## 2. Register (Cordial Press two-leaf auth)

Desktop >=1024 px: poster leaf + overlapping invitation slip (max 1180 px paste-up; slip 432 px, overlap 24 px, 5 px 5 px hard shadow, flat 4 px Cordial spine at left). Compact/Android: compact masthead + slip stack. The frame is schematic; copy/validation are listed below.

```text
+--------------------------------------------------------------------------------------+
|  [V(*)mto]   wordmark 36-40px     |   (*) VIMTO CORDIAL Co.  INVITATION No. 01       |
|  CORDIAL PRESS - PRIVATE CELLAR   |                           [[ NEW MEMBER ]]       |
|                                   |   ---------------------------------------------  |
|                                   |   Create your account  << Fraunces 28/34 >>      |
|  Private                          |   Vimto is invite-only. You'll need a            |
|  communication,                   |   registration code to join.                     |
|  without the                      |                                                  |
|  bloat.                           |   01  Registration code (required)               |
|  << Fraunces poster 40-64px >>    |   +------------------------------------------+   |
|  << line-height 0.98 >>           |   | (*) REG-9X2Q-7KPD                        |   |
|                                   |   +------------------------------------------+   |
|          << giant CordialDrop >>  |   Ask the person who invited you for a code.     |
|      << watermark, aria-hidden >> |   << code stamp box: ink 1.5px + 2px shadow >>   |
|        << partial crop at edge >> |                                                  |
|                                   |   02  Username (required)                        |
|  measure grid: 32px hairlines     |   __________________________________________     |
|  + 1 vertical Cordial margin rule |   alex_v                        << ruled line >> |
|  at 24px from text edge           |   3-32 characters. Lowercase letters,            |
|                                   |   numbers, periods, and underscores.             |
|  PRIVATE CORDIAL - SMALL CIRCLE   |   This is how friends find you.                  |
|  EST. 2026                        |                                                  |
|                                   |   03  Display name (required)                    |
|                                   |   __________________________________________     |
|                                   |   Alex                                           |
|                                   |                                                  |
|                                   |   04  Password (required)          [Show]        |
|                                   |   __________________________________________     |
|                                   |   .......................................        |
|                                   |   At least 8 characters. Up to 128.              |
|                                   |                                                  |
|                                   |   [[            Create account            ]]     |
|                                   |   << Cordial stamp: ink outline + hard shadow >> |
|                                   |   << 90ms press; hover lift fine pointers only >>|
|                                   |                                                  |
|                                   |   Already have an account?     Sign in <<link>>  |
|                                   |   << slip: 4px Cordial spine, 5px 5px shadow >>  |
+--------------------------------------------------------------------------------------+
```

**Phase 1 behavior and labels (unchanged):** four required fields. Username is lowercased while typing, 3-32 chars `[a-z0-9_.]`; helper "3–32 characters. Lowercase letters, numbers, periods, and underscores. This is how friends find you." Display name 1-64; helper "The name shown in chats. You can change it later." Password 8-128 with show/hide `IconButton` (`aria-label` Show/Hide password, `aria-pressed`); helper "At least 8 characters. Up to 128." Registration code is case-insensitive; displays uppercase in monospace for convenience (`text-transform: uppercase`, `autoCapitalize="characters"`, `autoComplete="off"`, `autoCorrect="off"`, `spellCheck={false}`); helper "Ask the person who invited you for a code."; empty error "Enter your registration code."

**States:** primary stamp "Create account" -> "Creating account..." with spinner, fields read-only; 403 field error "That registration code isn't valid or has already been used."; 409 field error "That username is already taken. Try another." followed by "Already yours? Log in instead" link (switches to Login with username prefilled); 429 warning band "Too many attempts. Try again in N seconds." + countdown-disabled stamp; offline form alert "You're offline. Connect to the internet to create your account."; server error "Something went wrong on our side. Try again."; **on 201** client immediately signs in with the same username/password and enters the Phase 1 shell; only if auto sign-in fails does it switch to Login with username prefilled + success notice "Account created. Sign in to continue." (Password focused on desktop, heading on touch). Field indices are `aria-hidden`; real labels remain "Registration code", "Username", "Display name", "Password".

**Android <768 px:** compact masthead (~160-190 px): wordmark 28-30 px + Fraunces 28/34 "Private communication, / without the bloat." + small Drop watermark/seal on canvas + measure grid; slip below with 16 px side margins, 4 px radius, 3 px hard shadow, 18-20 px padding, starts within first viewport. Fields 48 px touch height / 16 px input text; code box 48 px with 16 px Drop prefix; primary stamp full-width 48 px; switch link 44 px hit height; bottom padding includes safe-area inset; vertical scroll only; no hover-only cues.

---

## 3. Login (Cordial Press two-leaf auth)

Same paste-up as Register; slip variant is RETURNING MEMBER. The success notice slot inside the slip is shown only for the registration fallback; all notices are inline status bands (not a banner or modal).

```text
+--------------------------------------------------------------------------------------+
|  [V(*)mto]   wordmark 36-40px     |   (*) VIMTO CORDIAL Co.  INVITATION No. 01       |
|  CORDIAL PRESS - PRIVATE CELLAR   |                       [[ RETURNING MEMBER ]]     |
|                                   |   ---------------------------------------------  |
|                                   |   Welcome back          << Fraunces 28/34 >>     |
|  Private                          |   Sign in to your private corner of Vimto.       |
|  communication,                   |                                                  |
|  without the                      |   +------------------------------------------+   |
|  bloat.                           |   | [v] Account created. Sign in to continue. |  |
|  << Fraunces poster 40-64px >>    |   +------------------------------------------+   |
|                                   |   << optional success notice: ONLY when       >> |
|          << giant CordialDrop >>  |   << registration auto sign-in failed         >> |
|      << watermark, aria-hidden >> |                                                  |
|                                   |   01  Username (required)                        |
|  measure grid: 32px hairlines     |   __________________________________________     |
|  + vertical Cordial margin rule   |   alex_v                        << ruled line >> |
|                                   |                                                  |
|  PRIVATE CORDIAL - SMALL CIRCLE   |   02  Password (required)          [Show]        |
|  EST. 2026                        |   __________________________________________     |
|                                   |   .......................................        |
|                                   |                                                  |
|                                   |   [[              Sign in               ]]       |
|                                   |   << Cordial stamp, full width 48px >>           |
|                                   |                                                  |
|                                   |                                                  |
|                                   |   New to Vimto?                                  |
|                                   |   Create an account with a registration code.    |
|                                   |   << underlined switch link, 44px touch >>       |
|                                   |                                                  |
|                                   |   << slip: flat 4px Cordial spine at left, >>    |
|                                   |   << 1.5px ink outline, 5px 5px hard shadow >>   |
+--------------------------------------------------------------------------------------+
```

**Phase 1 behavior and labels (unchanged):** heading "Welcome back"; subcopy "Sign in to your private corner of Vimto."; fields **Username** (index 01; `autoComplete="username"`, lowercased) and **Password** (index 02; show/hide, `autoComplete="current-password"`, helper none); primary stamp **Sign in** -> "Signing in..." (disabled while submitting; fields read-only); switch line "New to Vimto?" + **Create an account with a registration code.** No "Remember me".

**States:** 401 "Incorrect username or password." (focus Password; never say which field); missing fields "Enter your username." / "Enter your password."; 429 countdown-disabled warning band; offline "You're offline. Connect to the internet to sign in."; network "Can't reach Vimto right now. Try again in a moment."; inline notices: "Signed out." (info after sign-out), "Your session has expired. Sign in again." (warning/info), "Account created. Sign in to continue." (success fallback only). Inline notice = stamp band (1.5 px tone outline, tonal subtle fill, 2 px radius, optional 2 px print shadow; icon + text; `role="status"`/`role="alert"`).

**Focus:** desktop -> Username (Password when username prefilled from fallback); touch -> slip heading. Ring 2 px focus colour, 2 px offset. On success -> Phase 1 shell (future: F-02 bootstrap). Non-Tauri browser preview shows under the slip in muted mono/caption with Info icon: "Browser preview: sign-in works, but your session ends when you reload this page."

**Android:** same compact masthead + slip stack as Register (RETURNING MEMBER; heading Welcome back; two fields; full-width Sign in stamp).

---

## 4. Phase 1 authenticated placeholder shell + Profile (Cordial Press restyle)

Shipped Phase 1 information architecture, restyled. Desktop >=900 px shows the two leaves side by side (welcome left, profile right) within a 980 px max-width spread; the frame stacks them so fields stay legible. Android stacks exactly as drawn with the masthead tightened.

```text
+------------------------------------------------------------------------------+
|  [V(*)mto]  PRIVATE CELLAR        (AV) Alex  @alex         [[ Sign out ]]    |
|  << masthead 72px, ink bottom rule; avatar 40px ink ring + hard shadow >>    |
|  ==========================================================================  |
|  +--- MEMBERSHIP - PRIVATE CELLAR -------------------+   << leaf 1 >>        |
|  |  (*) MEMBERSHIP - PRIVATE CELLAR         ( Seal ) |                       |
|  |                                         << Drop + Measure >>              |
|  |  You're in                << Fraunces 32/38 >>     |                      |
|  |  Your account is ready, Alex. Communities,        |                       |
|  |  text channels, and voice are arriving in later   |                       |
|  |  phases -- there is nothing to join or send yet.  |                       |
|  |  ================================================ |                       |
|  |  01   [users] Communities       [[ COMING LATER ]] |                      |
|  |  ------------------------------------------------ |                       |
|  |  02   [msg]   Messaging         [[ COMING LATER ]] |                      |
|  |  ------------------------------------------------ |                       |
|  |  03   [voice] Voice             [[ COMING LATER ]] |                      |
|  |  ================================================ |                       |
|  |  SHEET 01 - PRIVATE CELLAR    << optional folio >> |                      |
|  +---------------------------------------------------+                       |
|  << mobile: leaf 1 stacks FIRST; Drop watermark crops in top-right >>        |
|  << rows are a ledger: mono index + Lucide icon + label + stamp badge >>     |
|                                                                              |
|  +--- PROFILE - 01 ---------------------------------+   << leaf 2 >>         |
|  |  Profile                    << Fraunces headline >> |                     |
|  |  Signed in as @alex. Usernames can't be changed   |                       |
|  |  in this release.                                 |                       |
|  |  ================================================ |                       |
|  |  (ok) Profile updated.     << inline status band >> |                     |
|  |  ------------------------------------------------ |                       |
|  |  01  Display name (required)                      |                       |
|  |  _______________________________________________  |                       |
|  |  Alex                                             |                       |
|  |  The name shown in chats.                         |                       |
|  |                                                   |                       |
|  |  02  Bio                                 0 / 280  |                       |
|  |  +---------------------------------------------+  |                       |
|  |  | Tell people a little about yourself.        |  |                       |
|  |  |                                             |  |                       |
|  |  +---------------------------------------------+  |                       |
|  |  Optional. A short note about you.                |                       |
|  |  << boxed textarea, 1.5px ink outline, 4px radius>> |                     |
|  |                                                   |                       |
|  |  03  Avatar URL                                   |                       |
|  |  _______________________________________________  |                       |
|  |  https://...                                      |                       |
|  |  Optional. A direct image link (http or https,    |                       |
|  |  up to 512 characters).                           |                       |
|  |                                                   |                       |
|  |  [[ Save changes ]]     [ Discard changes ]       |                       |
|  |  << primary stamp 40px >>  << quiet/disabled >>   |                       |
|  +---------------------------------------------------+                       |
|  ==========================================================================  |
|  + SERVER: (ok) connected  vimto-api 0.1.0    VIMTO - CORDIAL PRESS          |
|  << colophon mono-sm; unreachable shows (!) Server: unreachable + Retry >>   |
+------------------------------------------------------------------------------+
```

**Motif placement:** Drop tittle in masthead wordmark; avatar monogram fills Cordial; seal md + Drop watermark in welcome leaf; measure rule above the numbered rows; row indices `01`-`03` and stamp badge text use Azeret Mono; profile overline `PROFILE - 01`; both leaves are 4 px-radius slips with 1.5 px ink outlines and 4 px 4 px hard print shadows (no rounded-card SaaS look); no Drop in buttons, fields, status bands or footer. The memory-only browser note appears above the leaves as a quiet info band: "This session is kept in memory only and ends when you reload the app." (Tauri builds hide it).

**Shipped copy and behavior (must stay identical):** heading "You're in"; body "Your account is ready, {display name}. Communities, text channels, and voice are arriving in later phases — there is nothing to join or send yet."; upcoming rows "Communities", "Messaging", "Voice" + "Coming later". Profile: Display name 1-64 helper "The name shown in chats."; Bio optional <=280 helper "Optional. A short note about you." placeholder "Tell people a little about yourself." counter always visible `n / 280`; Avatar URL optional <=512 full `http`/`https` image URL helper "Optional. A direct image link (http or https, up to 512 characters)." placeholder `https://…`. Save changes disabled until dirty+valid, loading label "Saving changes…", PATCHes only changed fields and explicit `null` clears Bio/Avatar URL; Discard changes disabled when clean, restores values; success is the inline `role="status"` alert "Profile updated." (persistent band, not toast); errors inline as implemented (offline "You're offline. Reconnect to save your profile."). Header Sign out = tonal vermilion `danger-outline` stamp (LogOut icon + label, no dialog, 44 px min touch). Footer server line: checking / connected + app name/version / unreachable + Retry. An invalid Avatar URL image silently falls back to the monogram; there is no color picker.

**Responsive:** desktop >=900 px = two leaves side by side, 32 px gutter; 768-899 px single column; Android <768 px single column, 16 px side padding + safe areas, leaf padding 18-20 px, 3 px print shadow, Save changes above Discard changes as full-width 48 px stamps, masthead 64 px min (Sign out may move to its own row under 360 px); identity truncates but Sign out never does. Press transform 90 ms (disabled under reduced motion); focus ring 2 px / 2 px offset never clipped by print shadows.

---

## 5. Desktop main shell + text channel (future Cordial Press target)

Conceptual layout: numbered community plates in the spine, ruled channel index, masthead header, ledger message rows (no bubbles), index-card composer. Structure and IA stay as UX_SPEC; this is the target visual language.

```text
 +---------+------------------------+-----------------------------------------------+-------------+      
 | [V(*) ] |  HEARTH & HOME  [menu] |  01  # general             [Members] [stamp] |  MEMBERS  4 |       
 |  SPINE  |  COMMUNITY 01          |  ===========================================  |  ========== |      
 |  (01)   |  ====================  |  TODAY                                      |  OWNER      |        
 |  [HH]   |  TEXT CHANNELS - 01-03 |  -------------------------------------------  |  (AV) Alex  |      
 |  [v]    |  01  # general         |  | 10:02 | (SA) Sam  [ADMIN]                 |  ADMIN      |       
 |  [02]   |  02  # random      (*)|  |       | Hello everyone! Welcome to      |  (SA) Sam ~ |          
 |  [03]   |  03  # off-topic       |  |       | Hearth & Home.                 |  MEMBERS    |          
 |  ...    |  ====================  |  |       |                                |  (JO) Jo  @ |          
 |  +      |  VOICE CHANNELS - 04+  |  | 10:03 | (AV) Alex (You)                |  (MA) Max @ |          
 |  (You)  |  04  ~ Lounge     (2)  |  |       | Happy Friday!                  |  (LE) Lee - |          
 |         |  05  ~ AFK             |  |       |               << no bubble >>   |             |         
 |         |                        |  |       | [Copy] [More]   << hover/focus |             |          
 |         |  ====================  |  |       |                   stamp bar >>|             |           
 |         |  (AV) Alex  @alex  [*] |  |       |                                |             |          
 |         |                        |  | 10:07 | (SA) Sam  [ADMIN]              |             |          
 |         |                        |  |       | This message was deleted.      |             |          
 |         |                        |  |       | << struck ledger tombstone >>  |             |          
 |         |                        |  |       |                                |             |          
 |         |                        |  | 10:14 | (JO) Jo                        |             |          
 |         |                        |  +-------+--------------------------------+-------------+          
 |         |                        |  +-------------------------------------------+                     
 |         |                        |  | (*) TO: #general         0 / 2,000       |                      
 |         |                        |  | Message #general                          |                     
 |         |                        |  |                     [[ Send ]]  <<stamp>> |                     
 |         |                        |  +-------------------------------------------+                     
 +---------+------------------------+-----------------------------------------------+                    
 | << rail: 48px numbered plates, 8px unread Drop (*), 2px Cordial edge marker for selected; bg sunken >>
 +---------+------------------------+-----------------------------------------------+                    
 << sidebar masthead = Fraunces headline; section headings = Azeret overline + measure rule >>           
```

**Motif placement:** rail = 72 px spine with 48 px numbered plates (Azeret index + monogram), unread 8 px Drop, selected 4x28 Cordial indicator bar; channel rows = `index 01 | icon | name` ledger rows with unread Drop + rectangular count stamp, selected 2 px Cordial edge marker; sidebar masthead in Fraunces `headline` with overline `COMMUNITY 01`; content header overline `CHANNEL 01 - TEXT` + Fraunces `headline` `# general`; message rows = 56 px timestamp margin (Azeret Mono `mono-sm`), 40 px avatar stamp, author 600 + role stamp badge, 16/24 body, no bubbles; hover/focus reveals 28 px stamp action buttons; date divider = 1 px rule + Azeret Mono uppercase `21 DEC 2026`; new divider = Drop lead + `NEW`; tombstone = struck muted row; composer = index-card slip with `TO: #general` mono overline, rectangular Send stamp, no pill input; member list = flat ledger with mono counts and stamp role badges.

**States:** loading skeleton rows (flat ledger lines, static under reduced motion); empty channel = CordialSeal + folio `FIRST PAGE` + Fraunces "This is the start of #general." + body + active slip; unread = Drop + rectangular count; failed send = tonal danger wash + icon + "Not sent" + Retry/Remove; scroll-up = rectangular "New messages" stamp button; offline = honey notice strip + disabled slip; empty community = seal + "No channels yet".

---

## 6. Desktop voice channel view + ON AIR strip (future)

```text
 +---------+------------------------+-----------------------------------------------+-------------+               
 |  SPINE  |  HEARTH & HOME  [menu] |  04  ~ Lounge            [Members] [stamp]   |  MEMBERS  2 |                
 |  [HH]   |  TEXT CHANNELS - 01-03 |  ===========================================  |  ========== |               
 |  [v]    |  01  # general         |  (SA) Sam  [ADMIN]  ~ In voice               |  (SA) Sam ~ |                
 |  ...    |  02  # random          |  +--------------------------+                 |  (AV) Alex |                
 |  (You)  |  VOICE CHANNELS - 04+  |  |   (SA) Sam               |                 |  << flat   |                
 |         |  04  ~ Lounge  (2) (*)|  |   |||||  << honey meter >>|                 |    list,   |                
 |         |  05  ~ AFK             |  |   Speaking               |                 |    no card>>|               
 |         |                        |  +--------------------------+                 |             |               
 |         |                        |  +--------------------------+                 |             |               
 |         |                        |  |   (AV) Alex  (You)       |                 |             |               
 |         |                        |  |   |||||  connected       |                 |             |               
 |         |                        |  +--------------------------+                 |             |               
 |         |                        |  << slabs: surface-2, 6px radius, ink hairline>>|             |             
 |         |                        |                                               |             |               
 |         |                        |  You can browse other channels; voice stays.  |             |               
 |         |                        +-----------------------------------------------+-------------+               
 |         |  ======================+-----------------------------------------------+-------------+               
 |         |                        | [ON AIR] (*) Lounge  ||||| Voice connected  [Mute] [Deaf] [[ Disconnect ]] |
 |         |                        | << honey square tally + Azeret ON AIR; Fraunces channel name >> |           
 +---------+------------------------+-----------------------------------------------+-------------+               
```

**Motif placement:** voice slab = 6 px-radius surface-2 with 1.5 px hairline, avatar stamp 40-72 px, 5-tick CordialMeasure in honey when speaking (centre-out fill; static three-tick pattern under reduced motion), neutral MicOff/HeadphoneOff + visible "Muted"/"Deafened" labels. ON AIR strip = full-width docked surface-2 with 1.5 px top ink rule, 8x8 px honey square tally + Azeret Mono overline `ON AIR` in honey + Fraunces `headline` channel name + mono count; Mute/Deafen are neutral ghost controls; Disconnect is a tonal vermilion stamp (1.5 px danger-fg outline, PhoneOff + label, hard print shadow). Never use the CordialDrop in honey. Labels remain: Join voice, Switch here, Disconnect, Mute, Deafen.

**Not-connected states:** empty -> seal + "No one's here yet" + body + primary `[[ Join voice ]]`; occupied -> slabs + `[[ Join voice ]]`; requesting permission -> CTA disabled "Requesting microphone access..." + `[ Cancel ]`; denied -> inline alert "Microphone access is blocked..." + `[[ Try again ]]`; connecting -> status + `[ Cancel ]`; reconnecting -> bar visible with outlined tally + "Reconnecting voice...", Mute/Deafen disabled, Disconnect active; after 15 s -> alert "Voice disconnected" + Reconnect/Dismiss. Mic permission is requested only after Join voice.

---

## 7. Android - channel list (future)

```text
+------------------------------------------+
|[status bar / safe-area inset]            |
| (HH) Hearth & Home                    [v]|
|------------------------------------------|
| COMMUNITY 01 - CHANNELS                  |
| 01  # general                        (3) |
| 02  # random                       (*)   |
| 03  # off-topic                          |
|                                          |
| VOICE CHANNELS - 04+                     |
| 04  ~ Lounge             (SA)(JO) +1     |
| 05  ~ AFK                                |
|                                          |
|                                          |
|------------------------------------------|
| [Communities]   [Friends (2)]   [You]    |
|[gesture bar / safe-area inset]           |
+------------------------------------------+
```

**Motif placement / notes:** header = community switcher button with overline `COMMUNITY 01 - CHANNELS`; rows are 48 px ledger rows with Azeret index `01`, icon, name; unread 8 px Drop + rectangular count stamp; voice rows show up to two overlapping 18 px outlined avatars + mono count; section headings use Azeret Mono overline + 1.5 px measure rule (16 px Cordial segment). Tapping a text channel pushes Chat; tapping a voice channel pushes the voice view with explicit `[[ Join voice ]]`; no mic request on this screen. Bottom navigation = 56 px + safe-area bar on canvas with 1.5 px top rule; active tab gets a 2 px Cordial top indicator + emphasis; nav semantics (not pill tabs). Empty/loading/error states use seal + folio + stamp notices; no rounded skeleton cards.

---

## 8. Android - chat (future)

```text
+------------------------------------------+
|[status bar / safe-area inset]            |
| [<]  01 # general    [Members]  [stamp]  |
|==========================================|
|                 TODAY                    |
| ---------------------------------------- |
| 10:02 (SA) Sam  [ADMIN]                  |
|       Hello everyone! Welcome to         |
|       Hearth & Home.                     |
|                                          |
| 10:03 (AV) Alex (You)                    |
|       Happy Friday!                      |
|                                          |
| 10:07 (SA) Sam  [ADMIN]                  |
|       This message was deleted.          |
|       << struck muted ledger tombstone>> |
|                                          |
| 10:14 (JO) Jo                            |
|       ... three small (*) Drops          |
|       Jo is typing...                    |
|                                          |
|+----------------------------------------+|
|| (*) TO: #general            0 / 2,000  ||
|| Message #general                       ||
||                   [[ Send ]]  <<stamp>>||
|+----------------------------------------+|
|[gesture bar / safe-area inset]           |
+------------------------------------------+
```

**Motif placement / interaction:** header = 56 px app bar + ink bottom rule, Azeret Mono channel index/overline, Fraunces `headline` channel title (UI heading where height constrained), Back `[<]`, Members, More stamp; message rows = no bubbles, margin timestamps in Azeret Mono `mono-sm` (10:02), avatar stamps on the first message of a group, author UI 600 + role stamp badge, 16/24 body; date divider = 1 px rule + mono uppercase `TODAY`; tombstone = struck muted row with Trash2 + copy; typing = three 4 px CordialDrops (static 45% opacity under reduced motion) + UI caption; composer = index-card slip with `TO: #general` mono overline + counter, focus shows 16 px Drop at the left and 2 px outline, rectangular Send stamp 44 px. No tab bar on pushed screens; Back pops to list; active voice keeps the 56 px ON AIR mini-bar above the gesture inset. Android Enter inserts newline, Send button sends. Long-press or the visible More stamp button opens a 48 px-row action sheet: View profile, Copy text, Delete message (own, vermilion tone + icon). Touch targets >=44 px.

---

## 9. Android - voice connected: ON AIR mini-bar + expanded sheet (future)

### 9A. Root tab with mini-bar

```text
+------------------------------------------+
|[status bar / safe-area inset]            |
| (HH) Hearth & Home                    [v]|
|------------------------------------------|
| COMMUNITY 01 - CHANNELS                  |
| 01  # general                        (3) |
| 02  # random                             |
| 03  # off-topic                          |
|                                          |
| VOICE CHANNELS - 04+                     |
| 04  ~ Lounge            (SA)(JO) +1      |
| 05  ~ AFK                                |
|                                          |
|------------------------------------------|
| [|] ON AIR  Lounge  2   [Mute][Deafen][x]|
| [Communities]   [Friends (2)]   [You]    |
|[gesture bar / safe-area inset]           |
+------------------------------------------+
```

**Mini-bar (56 px + bottom safe-area context):** stamped strip with 1.5 px ink top rule + 3 px hard print shadow; left ~60% is one large expand button (>=44 px high) with 8 px honey square tally, Azeret Mono `ON AIR` overline in honey, channel name UI `label-md` 600 truncated, mono count; right 44x44 icon buttons Mute, Deafen, Disconnect (PhoneOff; danger-ghost square; accessible names "Mute microphone", "Deafen", "Disconnect from Lounge"). Docked above tab bar on root tabs; replaces the tab bar row at the bottom safe edge on pushed screens. Reconnecting changes tally to outlined + "Reconnecting voice...", with Mute/Deafen disabled, Disconnect active. Tap left or swipe up opens 9B; buttons do not expand. No CordialDrop in the bar.

### 9B. Expanded ON AIR sheet (BottomSheet)

```text
+------------------------------------------+
|[dimmed channel list behind scrim]        |
|[dimmed app content / scrim]              |
|+----------------------------------------+|
||                  ====                  ||
||  [|] ON AIR            [Close x]       ||
||  Lounge                   <<Fraunces>> ||
||  Voice connected - 2 people            ||
||                                        ||
||  (SA) Sam   [|||||] Speaking           ||
||  (AV) Alex  (You) connected            ||
||                                        ||
||  [[ Mute ]]  [[ Deafen ]]              ||
||  [[ Disconnect ]]  [ View channel ]    ||
||  [gesture bar / safe area]             ||
|+----------------------------------------+|
+------------------------------------------+
```

**Sheet:** surface-1, 1.5 px ink outline, 10 px top radius, 5 px hard print shadow; 36x4 px ink handle (2 px radius); header = honey tally + Azeret Mono `ON AIR` overline, channel name in Fraunces `headline`, status in UI body; participant rows with 5-tick honey Measure (static under reduced motion), neutral mute/deafen icons + text; large labelled stamp controls >=48 px: Mute/Deafen neutral, Disconnect tonal danger-outline (PhoneOff + label, 1.5 px danger-fg outline, hard print shadow); `[ View channel ]` underlined quiet button closes the sheet and navigates. Scrim/Back/Esc/swipe-down/Close close without disconnecting. No pattern texture in the sheet; no Drop as tally.

---

## 10. Incoming call overlay + outgoing ringing (future)

```text
+----------------------------------------------------------+
|                                                          |
|                 [|] INCOMING CALL   * tally             | 
|                                                          |
|                      .-------------.                     |
|                     |    (SA) Sam   |  <<avatar stamp>>  |
|                      '-------------'                     |
|                                                          |
|                        Sam         <<Fraunces headline>> |
|                       @sam         <<Azeret mono>>       |
|                                                          |
|                  Incoming video call                     |
|                                                          |
|           [[ Decline ]]          [[ Accept ]]            |
|      <<tonal vermilion stamp>>  <<Cordial stamp>>        |
|                                                          |
|      Calls ring only while Vimto is open. 30s timeout.   |
+----------------------------------------------------------+
```

**Motif placement / behavior:** full-viewport fixed warm dark stage (`#11100D` both themes); centered stage card (`--call-card-bg` opaque, 1.5 px ink outline, 10 px `--radius-xl`, 5 px hard print shadow); top overline = Azeret Mono `INCOMING CALL` (outgoing uses `RINGING`) + 8 px honey square tally; 112 px circular avatar stamp with 1.5 px ink ring + hard shadow and slow Cordial breathing ring (static under reduced motion); peer name in Fraunces `headline`, `@username` in Azeret Mono `mono-sm`; two stamp buttons side by side >=48 px: **Decline** = tonal vermilion danger-outline (PhoneOff + label, 1.5 px danger-fg outline + hard print shadow), **Accept** = Cordial primary stamp (Phone/Video + label). Outgoing: same card, "Calling Sam..." / "Ringing...", single neutral secondary stamp `[[ Cancel ]]` (PhoneOff icon), 30 s timeout. No Close X, no Drop, no scrim-click dismiss; Esc/Android Back ignored for incoming; initial focus on the heading container; Tab -> Decline -> Accept; ended dispositions show centered UI text (no confetti/glow).

---

## 11. Active video call overlay (future)

```text
+------------------------------------------+
|[status bar / safe-area inset]            |
| [|] ON AIR   Sam     Connected  02:14    |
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
| [|]  You are muted                       |
|                                          |
| [[ Mute ]] [[ Cam off ]] [[ End call ]]  |
| << round: neutral | danger >>            |
|[gesture bar / safe-area inset]           |
+------------------------------------------+
```

**Motif placement / behavior:** remote video fills the viewport on the dark stage `#11100D`; header and controls sit on the functional neutral ink scrim (never a colored gradient). Header: honey tally + Azeret Mono `ON AIR` overline, peer name in Fraunces `headline`, mono tabular "Connected · 02:14", optional neutral status "You are muted"; local self-view PiP is mirrored, 2 px light border, 8 px radius, `aria-hidden`; remote camera off shows avatar stamp + "{Name}'s camera is off" on `#27211B`. Bottom controls are circular stage stamps (56 px, 1.5 px ink outline + hard 2 px print offset, 90 ms press): Mute toggle (Mic/MicOff, `aria-pressed` = muted, neutral), Camera toggle (Video/VideoOff, `aria-pressed` = camera on, neutral; visible "Camera off" when off), End call solid vermilion danger stamp (60 px, PhoneOff + label). No Drop in controls. Reconnecting shows outlined tally + "Reconnecting call..." chip, media toggles disabled, End call active. Voice-only active call replaces video with a centered large avatar slab + honey Measure + Mute/End call.

---

## 12. Friends screen - desktop (future)

```text
+---------+----------------------+------------------------------------------------------------+    
|  [HH]   |  FRIENDS             |  Friends                                    [[ + Add friend ]] |
|  [v]    |  ==================  |  [All]  [Online]  [Pending (2)]  [Blocked]                |     
|  SPINE  |  > All               |  ========================================================  |    
|         |    Online            |  ONLINE - 3                                                |    
|         |    Pending (2)       |  (SA) Sam  @sam  In voice     [[Call]] [[Video]] [[...]]  |     
|         |    Blocked           |  (JO) Jo   @jo   Online       [[Call]] [[Video]] [[...]]  |     
|         |    Add friend        |  (MA) Max  @max  In a call   [Call-] [Video-] [[...]]      |    
|         |                      |  --------------------------------------------------------  |    
|         |                      |  OFFLINE - 1                                               |    
|         |                      |  (LE) Lee  @lee  Offline - 2h [Call-] [Video-] [[...]]     |    
|         |                      |  << flat ledger rows, 1px rules; no rounded friend cards>> |    
|         |  ==================  |                                                            |    
|         |  (AV) Alex  @alex [*]|                                                            |    
+---------+----------------------+------------------------------------------------------------+    
```

**Motif placement / notes:** sidebar heading overline `FRIENDS` + measure rule; content heading "Friends" in Fraunces `headline`; tabs are underline tabs (2 px Cordial indicator, no pill tabs); `[[ + Add friend ]]` is a Cordial stamp; Call/Video are 36/44 px stamp IconButtons (Phone, Video; `aria-label` "Call Sam" / "Video call Sam"); disabled state removes shadow/outline, dims to muted icon + `aria-disabled` + reason in label/tooltip (offline, already in a call, or local offline); presence = icon + shape + text (green check = Online, hollow ring = Offline, speaker glyph = In voice, handset = In a call). No coloured usernames; role/status stamps are rectangular 2 px radius. Block confirm/profile overlay are stamp-style slips.

---

## 13. Community settings - desktop dialogs (future; owner/admin)

### 13A. Invites tab

```text
+-----------------------------------------------------------------------------+    
| Community settings                                                   [Close x] | 
|-----------------------------------------------------------------------------|    
| [* Invites]       Members         Channels                                  |    
|-----------------------------------------------------------------------------|    
| COMMUNITY 01 - HEARTH & HOME                                                |    
|                                                                             |    
| INVITE CODE                                                                 |    
| +-----------------------------------------------------------------+ [[ Copy ]] | 
| |  VIMT-7K2Q-9XPD                                                 |             |
| +-----------------------------------------------------------------+             |
| Anyone with this code can join this community. Share it only with           |    
| people you trust.                                                           |    
|                                                                             |    
| [[ Rotate code ]]   << tonal vermilion stamp, RotateCw + label >>            |   
| Rotating invalidates the current code immediately.                          |    
+-----------------------------------------------------------------------------+    
```

### 13B. Members tab (roles, kick, owner danger zone)

```text
+-----------------------------------------------------------------------------+   
| Community settings                                                   [Close x] |
|-----------------------------------------------------------------------------|   
| Invites       [* Members]         Channels                                  |   
|-----------------------------------------------------------------------------|   
| MEMBERS - 5                                       [ Search members... ]     |   
|                                                                             |   
| OWNER                                                                       |   
| (AV) Alex (You)  @alex    [[ OWNER ]]                                 (lock) |  
|                                                                             |   
| ADMINS                                                                      |   
| (SA) Sam  @sam            [[ ADMIN ]]                          [ More ]     |   
|                                                                             |   
| MEMBERS                                                                     |   
| (JO) Jo   @jo             [[ MEMBER ]]                         [ More ]     |   
| (MA) Max  @max            [[ MEMBER ]]                         [ More ]     |   
| (LE) Lee  @lee            [[ MEMBER ]]                         [ More ]     |   
|                                                                             |   
| +-------------------------------------------------------------------------+ |   
| | DANGER ZONE (owner only)                                                | |   
| | [[ Delete community... ]]  Permanently deletes all channels, messages,  | |   
| |                            and memberships. This can't be undone.       | |   
| +-------------------------------------------------------------------------+ |   
+-----------------------------------------------------------------------------+   
```

**Motif placement / notes:** dialog = surface-1 leaf, 1.5 px ink outline, 8 px radius, 5 px 5 px hard print shadow; underline tabs (no pill segments); section headings = Azeret Mono overline + 1.5 px rule; invite code = stamp box (sunken fill, 1.5 px ink outline, 2 px 2 px hard shadow, Azeret Mono `mono-md` code) + Copy stamp IconButton; Rotate code = tonal vermilion stamp (RotateCw + label); member rows = flat ledger with monogram avatar, rectangular role stamp badges `OWNER`/`ADMIN`/`MEMBER` in Azeret Mono, trailing overflow stamp/menu; danger zone = single flat tonal vermilion block with 1.5 px danger-fg outline (NOT a nested card); Delete community entry = tonal danger-outline stamp with Trash2 + explicit label. Kick/Rotate/Delete confirms are stamped dialogs whose final action is a solid vermilion danger stamp beside Cancel. No CordialDrop in admin tables; Channels tab keeps ledger rows. All copy, role rules and confirmations are unchanged from UX_SPEC §M7.

---

## 14. Future Settings dialog - Profile tab (fields match Phase 1 Profile slip)

Future tabbed Settings dialog (720x560 desktop). Phase 1 ships the Profile slip inside the authenticated shell with the same fields/behavior. Cordial Press styling replaces the earlier swatch/160-char mock.

```text
+-----------------------------------------------------------------------------+   
| Settings                                                             [Close x] |
|-----------------------------------------------------------------------------|   
| > Profile            |  PROFILE - 01                                       |    
|   Account            |  Profile             << Fraunces headline 22/28 >>  |    
|   Voice & video      |  Signed in as @alex. Usernames can't be changed    |     
|   Notifications      |  in this release.                                   |    
|                      |  =================================================  |    
|                      |  (AV) Monogram fallback; image when Avatar URL loads |   
|                      |                                                     |    
|                      |  01  Display name (required)                        |    
|                      |  ________________________________________________   |    
|                      |  Alex                                               |    
|                      |                                                     |    
|                      |  02  Bio                                   42 / 280 |    
|                      |  +----------------------------------------------+   |    
|                      |  | Coffee, co-op games, and quiet weekends.     |   |    
|                      |  |                                              |   |    
|                      |  +----------------------------------------------+   |    
|                      |  Optional. A short note about you.                  |    
|                      |                                                     |    
|                      |  03  Avatar URL                                     |    
|                      |  ________________________________________________   |    
|                      |  https://example.com/alex.png                       |    
|                      |  Optional. A direct image link (http or https,      |    
|                      |  up to 512 characters).                             |    
|                      |                                                     |    
|                      |  (ok) Profile updated.  << inline status band >>    |    
|                      |  [[ Save changes ]]     [ Discard changes ]         |    
|                      |  << footer: server line + version in colophon >>    |    
+-----------------------------------------------------------------------------+   
```

**Notes:** profile fields match Phase 1 exactly: Display name 1-64, Bio <=280 with always-visible mono counter `n / 280`, Avatar URL optional http/https <=512; no color swatches; Save sends only changed fields and explicit null clears; Discard restores; success is inline status "Profile updated." (`role="status"`), not a toast. The Settings -> Account Sign out confirm dialog remains future; the Phase 1 header Sign out is a direct tonal stamp with no dialog. Voice & video and Notifications & sounds tabs remain placeholder lists with `Coming later` stamp badges (no enabled fake controls).

---

## 15. Empty states (Cordial Press signature)

No icon discs, no rounded cards. Page empty states use CordialSeal (md/lg) + optional Azeret Mono folio + Fraunces display-sm heading + UI body + stamp CTA; copy is normative from UX_SPEC §6.3.

```text
  +--------------------------------------------------------------------+ 
  |  : : : : : faint ledger grid on backdrop only (optional) : : : : :  |
  |                                                                    | 
  |                         .-------------.                            | 
  |                        |     (*)       |  << CordialSeal md >>      |
  |                        |    |||||      |  << Drop + honey Measure >>|
  |                         '-------------'                            | 
  |                                                                    | 
  |  (*) PLATE 01   << Azeret Mono overline folio, aria-hidden >>       |
  |                                                                    | 
  |                      No communities yet                            | 
  |                   << Fraunces display-sm 28/34 >>                  | 
  |                                                                    | 
  |        Have an invite code? Join a private community               | 
  |                  to start chatting.                                | 
  |                                                                    | 
  |                    [[ Join with code ]]  << Cordial stamp >>       | 
  |                                                                    | 
  +--------------------------------------------------------------------+ 
```

**Other empty states (same anatomy, copy unchanged):** No friends yet -> folio `NO ONE YET`, body "Add someone by their Vimto username to see when they're online and start a call.", `[[ + Add friend ]]`; No pending requests -> optional folio `ALL CLEAR`, body "Friend requests you send or receive will show up here.", `[[ + Add friend ]]`; No blocked users -> heading "No blocked users" (no folio required); Empty text channel -> heading "This is the start of #general.", body "Say hello — your first message will appear here.", no CTA, composer active (inline variant uses small Drop + UI heading, not a seal); Empty voice channel -> seal sm + optional folio `EMPTY ROOM`, heading "No one's here yet", body "Join voice to start talking. Your microphone stays off until you join.", `[[ Join voice ]]`; Online empty -> "No one's online right now" with no CTA. Folios are decorative (`aria-hidden`), never replace headings/body copy and never fake counts.

---

## 16. Offline / reconnecting notice strip (future)

### 16A. Desktop content excerpt (member list collapsed)

```text
 +----------------------------------------------------------------------------------+     
 |  01  # general               << Fraunces headline; 1.5px bottom rule >>   [Members] |  
 |  ==================================================================================  | 
 |  OFFLINE  (!) You're offline - messages will be available when you reconnect. [Retry] |
 |  ==================================================================================  | 
 |                                                                                      | 
 |  (SA) Sam  10:02 AM  [ADMIN]                                                         | 
 |  Hello everyone! Welcome to Hearth & Home.                                           | 
 |                                                                                      | 
 |  You're offline. Reconnect to send messages.                                         | 
 |  +--------------------------------------------------------------------------------+  | 
 |  | (*) TO: #general   0 / 2,000  (slip disabled)                                 |  |  
 |  +--------------------------------------------------------------------------------+  | 
 +--------------------------------------------------------------------------------------+ 
```

### 16B. Android top notice strip (above app bar)

```text
+------------------------------------------+
|[status bar / safe-area inset]            |
| ! OFFLINE                                |
| You're offline - messages will be        |
| available when you reconnect.            |
|             [[ Retry ]]                  |
|==========================================|
| [<] 01 # general   [Members]   [stamp]   |
|------------------------------------------|
| 10:02 (SA) Sam [ADMIN]                   |
| Hello everyone! Welcome to Hearth & Home.|
|                                          |
| ... cached rows read-only ...            |
|                                          |
|+----------------------------------------+|
|| (*) TO: #general  (slip disabled)      ||
|+----------------------------------------+|
| You're offline. Reconnect to send        |
| messages.                                |
|[gesture bar / safe-area inset]           |
+------------------------------------------+
```

**Motif placement / behavior:** notice strip = flat honey `warning-bg-subtle` in document flow, WifiOff/LoaderCircle 16 px + UI copy in `warning-fg`, 1.5 px `warning-fg` bottom rule; optional Azeret Mono overline `OFFLINE` / `RECONNECTING` (framing only; the full sentence stays). No gradient, shadow, pill or card. Reconnecting swaps copy to "Reconnecting..." with a neutral progress glyph (static under reduced motion) and no Retry. Back online: strip unmounts; toast "Back online." (stamp strip, 3 s, polite status). No Drop in the notice strip. Disabled composer slip = surface-3, no outline/shadow, muted text, no Drop. Active voice during reconnect shows ON AIR mini-bar with outlined tally + "Reconnecting voice..." (Mute/Deafen disabled, Disconnect active); after 15 s alert with Reconnect/Dismiss. Cached message rows keep 16/24 text; no layout shift. Session expiry = stamped dialog "Your session has expired." / "Sign in again to continue." / `[[ Sign in ]]`.

---

## 17. Motif placement quick reference

| Surface | Drop `(*)` | Measure `|||||` | Seal / folio | Mono index | Stamps `[[ ]]` |
|---|---|---|---|---|---|
| Splash | Seal centre + wordmark tittle | Tick loader (static reduced motion) | Seal md + folio | Status overline | Retry notice only |
| Auth poster/slip | Tittle, overline lead, code-box prefix, watermark | Optional footer end-mark | Overline stamp + folio | Field indices 01-04, invitation overline | Primary auth, Retry/notice actions |
| Phase 1 shell | Tittle, avatar fill, seal/watermark lead | Seal ticks only | Seal md in welcome leaf; optional folio | Rows 01-03, PROFILE - 01, server line | Sign out, Save changes, Coming later badges |
| Rail/sidebar | Unread Drop (8 px) | - | - | Plate index, channel index | Rail plates hover/selected shadow, + button |
| Messages | New-divider lead; typing 3 drops | Speaking relation only (Measure reserved for voice) | - | Margin time, date divider, counts | Hover/mobile action stamps, Send, Retry/Remove |
| Voice/calls | Never as voice status glyph | Speaking ticks (honey) in slabs/ON AIR/sheet/active call | - | ON AIR overline, timer, counts | Disconnect tonal, End call solid vermilion, Mute/Camera neutral |
| Empty/error/offline | Seal centre, folio lead | Seal ticks | Seal md/lg + folio | Optional folio | Retry/CTA stamps |

**Source authority:** every CSS variable referenced here is defined in DESIGN_TOKENS.md; every motif path/size rule is in BRAND.md §3 and DESIGN_TOKENS.md §10.1. If ASCII annotations above conflict with those files, the token and brand specs win.
