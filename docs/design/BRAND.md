# Vimto — Modern Cordial Brand & Design System

**Status:** Owner-approved direction, replacing the earlier direction. Source of truth: the Stitch/Google Stitch export **`stitch_v_mto_design_system_shell/`** (`vimto_design_system.md`, `auth_desktop`, `auth_mobile`, `workspace_chat_desktop`, `workspace_chat_mobile`, `friends_desktop`, `friends_mobile`, `voice_call_desktop`, `voice_call_mobile`). Tokens live in [`DESIGN_TOKENS.md`](./DESIGN_TOKENS.md); behavior in [`UX_SPEC.md`](./UX_SPEC.md); components in [`COMPONENTS.md`](./COMPONENTS.md); frames in [`WIREFRAMES.md`](./WIREFRAMES.md).

> **Pitch:** Vimto is a calm, editorial-grade private workspace — one focused channel index, one generous reading column, and voice that drops into a dark stage when you need it. Modern Cordial keeps the warmth of a shared cordial in the palette and pairs an Instrument Sans `Vimto` wordmark with the owner-picked **Concept A “Meet” V** mark — two strokes meeting — while removing the paper, stamps, seals and ledger numbering that made the previous direction feel costumed.

*Brand name note: "Vimto" matches an existing beverage trademark; this visual identity deliberately avoids drink/droplet cues. Treat the name as a private/working codename if the project goes public (not legal advice).*

---

## 1. Concept & positioning

**Vimto — Modern Cordial.** "Cordial" is both the product (a concentrate shared among friends) and the tone: warm, direct, welcoming without being bubbly. "Modern" is the visual posture: restrained editorial software in the spirit of **Linear, Are.na and Cosmos** — flat tonal surfaces, crisp hairlines, one confident carmine accent, excellent type, quiet chrome around the conversation.

**What it is:** a single-sidebar community workspace with a centered content stream, Friends managed through the same left index, and a focused dark stage for voice and calls.

**What it is not:** a Discord mimic. No server icon rail, no permanent right-hand member column, no all-caps channel headers, no numbered ledger indices, no stamps, seals, ribbon motifs, paper grain or print shadows. No generic AI-startup look either: no purple/blue gradients, glassmorphism, glow, emoji icons or three-identical-feature cards.

**Mood words:** composed, warm-neutral, editorial, tactile through type and spacing rather than decoration, private, unhurried.

---

## 2. Design principles

1. **Calm structure over chrome.** One 256 px sidebar owns navigation (community switcher, channels, On Air card, self row); content gets a centered `max-w-3xl` reading column (`max-w-4xl` for Friends). If a region does not help the current task, it is not permanently on screen.
2. **Flat tonal depth.** Hierarchy comes from Radix-style surface stepping (`#111110` → `#191918` → `#1E1E1C` → `#262624` → `#31312E`) and 1 px hairlines. Nothing floats on a drop shadow. Overlays use a subtle scrim, not blur.
3. **One accent, used decisively.** Carmine `#C82838` marks the primary action in a region, active/unread dots and the right stroke of the Meet V mark (`#E5484D` on the dark tile). It is never wallpaper. On dark surfaces `#C82838` is **fill-only**; text/icon accent is `#FFB3B1`. On light, primary is `#A50423`.
4. **Type does the talking.** Instrument Sans carries every word — display headlines, the `Vimto` wordmark (800), UI, messages and labels. JetBrains Mono makes metadata precise. There is no serif or third typeface.
5. **Editorial density.** Messages are a readable 15/22 body column with 32 px monogram avatars, author + time on one baseline, and generous gaps. Timestamps stay quiet until hover/focus on desktop and remain plain on mobile.
6. **Quiet state, honest UI.** Presence, speaking, mute, unread and active states combine shape/icon + text + colour. Loading, offline, reconnecting and errors are explicit, never simulated.
7. **Plain, action-first language.** Labels say what the button does. No decorative numbering, no invented system jargon, no lore in error messages.

---

## 3. Palette & material

Palette primitives and measured contrast are in `DESIGN_TOKENS.md` §2; the essential story:

- **Dark (default): Sand/Charcoal.** Canvas `#111110`; sidebar/cards `#191918`; main container `#1E1E1C`; high surfaces `#262624`; highest/selected `#31312E`; surface variant `#2A2A28`; hairline `#2E2E2B`; strong outline `#7C7B74`; secondary text `#B5B3AD`; primary text `#EEEEEC`.
- **Light: Oat/Stone.** Canvas `#FDFDFC`; sidebar/cards `#F9F9F8`; container `#F1F0EF`; high `#E9E8E6`; highest `#E2E1DE`; white wells `#FFFFFF`; hairline `#CFCECA`; strong outline `#8D8D86`; secondary text `#63635E`; primary text `#21201C`.
- **Cordial Carmine.** `#C82838` is the brand/primary fill (white text 5.50:1). Dark text accent `#FFB3B1` (11.10:1 on canvas); dark hover `#B91B2F` (6.44:1 with white); dark active `#A50423` (7.95:1). Light primary `#A50423` (7.95:1 with white), light hover `#93000A` (9.35:1), light container `#C82838`, on-container `#FFE3E2` (4.54:1). The Meet V mark adds one graphic-only carmine: **`#E5484D`** bright carmine-on-dark for the right stroke on the `#1E1E1C` tile (4.27:1); the light tile uses `#EEEEEC` with `#D8D6D0` hairline and `#C82838` right stroke (4.74:1).
- **Status inks.** Success fill `#30A46C` with text grades `#3DD68C` dark / `#146C43` light; warning fill `#E5A000` with text grades `#E5A000` dark / `#8A5A00` light; error `#FFB4AB` dark / `#BA1A1A` light, containers `#93000A` dark / `#FFDAD6` light; teal info `#7DD4DD` dark / `#005B61` light.
- **Contrast discipline.** `#C82838` on dark is fill-only (3.43:1 on canvas, 2.37:1 on highest — not body text). White on `#FFB3B1` fails; use `#680012` on accent chips (7.72:1). Export's light success/warning fills are decorative/dot only; text uses the darker grades (`#146C43`, `#8A5A00`). Export's `outline-variant` inputs were raised to `--color-outline` for a 3:1 boundary. Dark focus ring is `#FFB3B1`, light focus ring `#A50423`.

**Material rules:** flat surfaces, 1 px hairlines, no texture, no gradients (except a neutral functional media scrim if video legibility requires it; never brand-coloured), no glass blur, no box-shadow elevation. Call stages are intentionally dark `#111110` in both themes.

---

## 4. Typography & wordmark

| Face | Licence | Where |
|---|---|---|
| **Instrument Sans** | SIL OFL 1.1 (Google Fonts, self-hosted woff2) | **All type:** display/headlines (`display` 36/42 700 −0.5, `display-sm` 28/34 700 −0.25, `headline` 24/30 700 −0.25), `Vimto` wordmark (800, −0.03em), UI and messages (`title-lg` 18/24 600, `title-md` 15/20 600, `body` 15/22 400, `body-sm` 13/18 400, `label` 14/20 600, `label-sm` 12/16 600 +0.4). |
| **JetBrains Mono** | SIL OFL 1.1 (Google Fonts, self-hosted woff2) | Metadata only: timestamps (`18:04`), `@username`, counts, invite codes, `⌘K` hints, call durations (`mono` 12/16 500, tabular figures). |

Exact role tokens and CSS shorthand are in `DESIGN_TOKENS.md` §3.2. **Every serif/display face is retired** — do not bundle, import or reference them. No runtime font CDN requests; ship both OFL licence files. Instrument Sans ≥16 px on Android inputs.

### Logo — Concept A “Meet” V

The owner-approved identity is a **rounded-square tile** with **two round-capped thick strokes forming a V** — left cream/ink, right carmine — that meet at the bottom. Two voices meeting = connection, not a drink. There is **no droplet, cordial cue, seal, measure, serif, or dot-over-i**.

- **Geometry (100 × 100 viewBox):** tile `rect x=2 y=2 width=96 height=96 rx=24`; left stroke `M27 27 L50 74`; right stroke `M73 27 L50 74`; `stroke-linecap="round"`, `fill="none"`. Reference stroke widths: at 92 px tile 2 / V 13; at 48 px tile 3 / V 14; at 32 px tile 3 / V 15; at 20 px tile 4 / V 16 (viewBox units). Sizes: **92 / 48 / 32 / 20 px** (`--logo-size-lg/md/sm/xs`).
- **Dark tile (default):** fill `#1E1E1C`, hairline `#2E2E2B`, left stroke `#EEEEEC`, right stroke `#E5484D`.
- **Light tile:** fill `#EEEEEC`, hairline `#D8D6D0`, left stroke `#111110`, right stroke `#C82838`.
- **Wordmark:** `Vimto` in **Instrument Sans 800, letter-spacing −0.03em**, line-height 1, colour `--color-on-surface`. Plain `i`; no dot, no tittle, no special glyph.
- **Lockup:** tile mark + **12–14 px gap** + wordmark, vertically centred. Sizes: desktop auth lockup 48 px mark + 34 px wordmark (14 px gap); mobile auth 32 px mark + 26 px wordmark (12 px gap); sidebar footer 20 px mark + 15 px wordmark (12 px gap); 92 px mark is the hero/app-icon master. Never render the wordmark below 15 px.
- **Clear space & minimums:** keep clear space ≥25% of tile size around the mark and ≥ cap-height around the lockup; minimum mark size 20 px; do not place text, borders or other icons inside the clear space.
- **Accessible name:** always **"Vimto"** (`aria-label="Vimto"` on the lockup; mark SVG `aria-hidden="true" focusable="false"` when the wordmark is adjacent).
- **Placement:** auth card top (lockup above `Welcome back`), Splash/restore, sidebar footer, app icon/favicon. The mark is not a status dot, unread badge, avatar fill, button icon or decorative watermark. Do not rotate, outline, glow, gradient, swap stroke colours, or invent alternate marks (no droplet/no B–D concepts).

**Iconography:** Lucide inline SVGs, 1.75 px stroke, round caps/joins, `currentColor`; 16 px inline, 20 px controls, 24 px empty/error headings. Never Material Symbols, icon fonts or emoji.

---

## 5. Shape, depth & motion

- **Radii:** 4 px (`xs`), 6 px (`sm`), **8 px controls** (buttons, inputs, channel and friend rows, segmented items), **12 px cards** (composer, add-by-username, On Air, voice rows, PiP, menus, toasts), **16 px containers** (auth card, dialogs, bottom-sheet top, call cards), 24 px reserved for large media, full only for avatars, dots, pills/count badges, circular call controls and the call control bar. The export's auth segmented tabs use full-radius pills; standard buttons and inputs stay 8 px.
- **Depth:** zero elevation shadows. Cards are `surface-low` (or `surface-high` for On Air) with 1 px outline-variant border. Selected sidebar/filter rows are `surface-highest` with a 6 px carmine dot. Inputs sit on `surface-lowest` with a 3:1 outline border; focus adds accent border + 2 px ring.
- **Motion:** crisp and minimal — 120 ms ease-out state changes, 200 ms `cubic-bezier(0.2, 0, 0, 1)` surface entry, 140 ms `cubic-bezier(0.3, 0, 1, 1)` exit. No press translation, bounce or parallax. Speaking rings pulse slowly (2 s) only while speaking; under `prefers-reduced-motion: reduce` all transforms/slides/pulses/shimmer are removed and rings become static 2 px success outlines.
- **Focus:** 2 px `--color-focus-ring` outline with 2 px offset (`#FFB3B1` dark / `#A50423` light); never removed without an equivalent indicator.

---

## 6. Layout & signature screens

- **Single-sidebar shell (desktop ≥1024):** a 256 px `surface-low` sidebar with right hairline holds the community switcher (28 px badge + community name + chevron, `Friends` link/trigger), plain channel rows (`general`, `match-clips`, `patch-notes`, voice `lounge` with a small count), a pinned **On Air** card when a voice room is active (success dot, room name, `2 in room`, overlapping 24 px avatars, carmine `Join`), and a footer self row (28 px avatar + username + 20 px Meet V mark + 15 px `Vimto` wordmark, with menu/settings/sign-out reachable from the community switcher). No server icon rail; no permanent right member column (member list lives behind the avatar-stack popover/dialog).
- **Chat canvas:** content header with large `title-lg` channel name (sentence-case, no `#` prefix in the title), 13 px topic, member avatar-stack pill (`SG KE BA 4`), search affordance (`⌘K`); centered `max-w-3xl` message stream and a rounded 12 px composer card on `surface-low` with quiet tool row, enter-to-send, and carmine `Send`.
- **Friends:** sidebar swaps to text filters `People / Online / Requests (1) / Blocked` with carmine active dot and carmine count pill; centered `max-w-3xl` (target `max-w-4xl`) canvas with `Online` / `2 friends available right now` header, a rounded **Add by username** card (`@username` mono input + carmine `Add Friend`), and hairline-divided friend rows with 36 px avatars + success presence dot/glyph, name + `@username` mono, status text, quiet `Voice` / `Video` / `Remove` text actions (mobile: `Voice` / `Video`).
- **Voice room / call:** roster-first voice sidebar (room name + success dot, `00:14:32` timer, participant rows with 40 px avatars and a 2 px success speaking ring + `Speaking` / `Listening` / `Muted` labels, quiet Mute/Deafen controls and carmine `Leave`); the full-bleed dark 1:1 call stage shows remote avatar/name, `1:1 Call · 04:18`, `HD Video` pill, PiP self-view, and a round pill control bar with Mute, Camera and carmine `End Call`.
- **Auth:** centered `max-w-md` card on canvas (`surface-low`, 16 px radius, hairline), **Meet V mark + Instrument Sans 800 `Vimto` wordmark lockup**, `Welcome back` + `Sign in to your communities and friends`, a two-item segmented tab `Sign In | Create Account`, rounded fields (`surface-lowest`, outline border, carmine focus), mono invite code on Create Account, full-width carmine submit. Mobile uses the same column without the card container, 16 px page padding (32 px mark + 26 px wordmark).
- **Splash / restore:** minimal centered Meet V mark + `Vimto` lockup with a quiet loading indicator on canvas; no seal, no motif.
- **Empty / error / offline:** flat, typographic states with Lucide icon, title in Instrument Sans `title-lg`/`title-md`, body `body-sm`, action button; offline is a quiet full-width banner strip with warning icon and text.

Frame-by-frame layout is in `WIREFRAMES.md`; component anatomy in `COMPONENTS.md`.

---

## 7. Copy strategy & voice

Copy is **direct, concise and free of decorative system jargon**. Standard labels are action-oriented and match the export:

| Where | Use | Avoid |
|---|---|---|
| Auth | Tabs `Sign In` / `Create Account`; heading `Welcome back`; subcopy `Sign in to your communities and friends`; submit `Sign In` / `Create Account`; placeholder `@username`, `VMT-XXXX-XXXX`; loading `Signing in…` / `Creating account…` | "Enter the realm", poetic loading text, numbered steps |
| Channels | Plain names `general`, `match-clips`, `patch-notes`, `lounge`; active dot + label; unread dot with accessible "Unread" | `01 # general`, all-caps headers, "channel 01" |
| Voice / calls | Sidebar card `Join` / `Join Lounge`; voice room `Leave`; calls `End Call` (compact mobile `End`); `Muted`, `Speaking`, `Listening`, `2 in room`, timer `00:14:32` | "Hang up", "Join voice channel" system phrasing, "ON AIR" broadcast metaphors |
| Friends | Filters `People`, `Online`, `Requests`, `Blocked`; `Add by username`; button `Add Friend` (mobile `Add`); row actions `Voice`, `Video`, `Remove`; `@username` in mono | Decorative counts, role-coloured names, "Add friend" title-case mix |
| Messages | Author name, mono time `18:04`, plain body; placeholder `Write a message…`; button `Send` | Ledger timestamps in margins, client-side "NEW" art, chat-bubble slang |
| Status / errors | Plain outcomes and one next step: `You're offline — messages will be available when you reconnect.`, `Incorrect username or password.` | Jargon (`WebSocket`, `ICE`), blame, jokes in errors |
| Identity | `@username` in JetBrains Mono; display name in Instrument Sans `title-md` | Numbered member IDs, role-coloured usernames |

**Voice attributes:** calm, warm, exact, unhurried. A careful friend who runs a tidy private club — not a brand campaign ("Unlock your circle", "Elevate your conversations"), not a novelty app. Sentence case for prose and helper sentences; Title Case for exported action labels (`Sign In`, `Create Account`, `Add Friend`, `Join Lounge`, `Send`, `End Call`). No exclamation marks. Progress labels use `…`. Complete sentences in helpers/errors end with a period. Destructive confirmations name the exact object and consequence; never rely on colour alone.

Placeholders in braces (`{name}`, `{seconds}`) are replaced with real values. Normative strings for errors, empty states and confirmations live in `UX_SPEC.md` §6.

---

## 8. Do / Don't & anti-AI-slop guardrails

**Do**
- Begin every screen in grayscale and let surface stepping, hairlines, spacing and type carry hierarchy.
- Spend carmine on one primary action per region, active/unread dots, the Meet V right stroke (`#E5484D` dark tile / `#C82838` light) and focus affordances.
- Keep the sidebar single and 256 px; center the chat/composer at `max-w-3xl`; make the call stage dark and full-bleed.
- Use Instrument Sans for every word — display, wordmark (`800`, −0.03em), UI and messages; use JetBrains Mono only for metadata. Use the Meet V tile mark with its 12–14 px lockup gap and 20 px minimum size.
- Use Lucide 1.75 px inline icons; pair every status colour with a glyph and a text label.
- Keep inputs on `surface-lowest` with a 3:1 outline border and a visible 2 px focus ring; keep touch targets ≥44 px.

**Don't**
- **No AI-slop gradients/glass/glow:** no purple/blue gradient accents, glassmorphism/backdrop blur, neon glow, gradient text/buttons, blurred orbs, grain/noise textures, emoji icons, 3D blobs.
- **No "tasteful template":** no cream + serif + terracotta landing-page look, **no serif/display fonts anywhere**, no numbered `01 —` overlines, no eyebrow labels on every block, no fade-in-on-everything.
- **No retired identity leftovers:** no stamps, seals, droplet/measure motifs, dot-over-i spelling, serif display faces, paper slips, hard offset print shadows, rotated stickers, washi tape, folio/ledger numbering, `#` hash-prefixed channel titles or poster/watermark auth pages. No logo Concept B/C/D marks.
- **No Discord clone:** no 72 px server icon rail, no permanent right member column, no all-caps channel headers, no role-coloured usernames, no purple/green/red username paint.
- **No pill-everything:** standard buttons/inputs are 8 px rounded rectangles; full radius only for avatars, dots, pills/count badges, call controls and the call bar.
- **No invented decoration:** no second accent hue competing with carmine; status colours are status-only; no fake counts, fake issue numbers or dead placeholder controls.
- **No colour-only state:** never remove text labels from presence, speaking, muted, unread, errors or destructive actions.

---

## 9. Free resources & references

| Resource | Licence | Link / note |
|---|---|---|
| Instrument Sans | SIL OFL 1.1 | Google Fonts (`fonts.google.com/specimen/Instrument+Sans`); self-hosted woff2 — all type including the 800 wordmark |
| JetBrains Mono | SIL OFL 1.1 | Google Fonts (`fonts.google.com/specimen/JetBrains+Mono`); self-hosted woff2 — metadata only |
| Radix Colors | MIT | `radix-ui.com/colors` — Sand/Charcoal dark + Stone/Oat light + red scales, carmine relationship in the export |
| Lucide | ISC | `lucide.dev` — 1.75 px stroke inline SVG icons |
| Inspiration (reference only) | — | Linear (`linear.app`), Are.na (`are.na`), Cosmos (`cosmos.so`) for calm editorial density and restraint |
| Stitch export screens | Owner-supplied | `auth_desktop`, `auth_mobile`, `workspace_chat_desktop`, `workspace_chat_mobile`, `friends_desktop`, `friends_mobile`, `voice_call_desktop`, `voice_call_mobile`, `vimto_design_system.md` |
| Logo reference (Concept A) | Owner-supplied | `vimto-logo-concepts/index.html` — geometry/colours/sizes for the Meet V tile + Instrument Sans wordmark |

Borrow mechanisms, not surfaces: no third-party brand colours, logos, layouts, copy or trade dress are reproduced.
