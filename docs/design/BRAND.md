# Vimto — Brand & Signature System

**Concept name:** **Cordial Press**  
**One line:** *A private cellar, set in ink — one drop, pressed by hand.*  
**Status:** Phase 0/1 design baseline, signature system revision. Companion to `DESIGN_TOKENS.md` (authoritative values), `UX_SPEC.md`, `COMPONENTS.md`, `WIREFRAMES.md`.

---

## 1. The idea

Vimto is a cordial: a small amount of concentrate that becomes a whole drink when you add water and company. "Private communication, without the bloat" is the same idea in software — a few friends, one shared table, nothing poured in to dilute it. **Cordial Press** makes that literal in a way a rounded-card chat template never could.

The interface behaves like a **small, hand-set printing press for one private cellar**: a paste-up of ruled index cards, invitation slips, stamped buttons, numbered entries and a single cordial drop used as the mark. *Press* works three ways — the fruit press that yields the cordial, the printing press that puts ink on paper, and the physical press of a thumb on a button. Every screen should look like it came off the same small press run: warm ink or oat paper, one carmine red, crisp 1.5 px rules, hard offset ink shadows, no blur, no glow. The reading surface stays quiet and familiar — conventional fields, plain labels and standard keyboard/touch behaviour — so the identity lives in composition, margins, materials and motion, never in making people re-learn how to sign in or type a message.

---

## 2. The five signature moves

1. **The drop is the tittle.** The wordmark "Vimto" is set in Fraunces with the dot of the `i` replaced by the **Cordial Drop** — a solid, slightly full-bellied teardrop. The same glyph is the unread marker, the registration-code stamp, the seal in empty states and the print mark in the app icon. One shape, used for one family of meanings: *a drop of something worth keeping* (the wordmark, unread/new, invite/code, empty/seal). It never replaces presence dots or standard UI icons.
2. **Every action is a stamp.** Buttons, primary/secondary/danger alike, are rectangular stamps: 4 px radius, 1.5 px ink outline, and a hard offset print shadow (3 px 3 px 0) with no blur. Hover lifts by −1 px and grows the shadow to 4 px; pressing translates +2 px, +2 px and collapses the shadow to 0 in **90 ms** — the button is physically stamped down. Disabled controls lose shadow and outline. Focus stays a separate, high-contrast 2 px ring with 2 px offset.
3. **The interface is numbered like a ledger.** Communities, channels, form fields and upcoming phases carry small mono indices (`01`, `02`, `03`) in **Azeret Mono**. Channels read `01 # general`, `02 ~ lounge`; auth fields read `01 — Username`, `02 — Password`; the placeholder shell lists `01 Communities / 02 Messaging / 03 Voice`. Numbers orient the reader and give the product its editorial rhythm; they are never decorative countdowns or fake metrics.
4. **No bubble chat on ruled paper.** Messages are entries in a margin-and-body ledger, not speech bubbles: mono timestamp in the left margin, avatar/author header on first message, plain 16 px body text aligned to one text column, hairline rules only for day/new/unread boundaries, monogram stamps and stamp-action buttons for hover/mobile actions. The composer is an **index card slip** — bordered, with a top line `TO: #general` and a footer of counts/hints — and a rectangular Send stamp, not a floating pill.
5. **Auth and empty moments are printed matter.** Login and Register are not a centered card under a logo. Desktop is a two-leaf paste-up: a ruled **poster** on the left with the tagline set large in Fraunces over a measure-grid and an oversized Drop watermark; a numbered **invitation slip** on the right with a heavy print shadow, ruled fields, a stamped registration-code box and one filled Cordial stamp for the primary action. Android stacks a compact poster masthead over the slip. Empty states use the drop seal and a folio, not a 72 px icon in a coloured circle. The authenticated shell is a **membership leaf + profile card** laid out like a two-page spread, followed by a colophon footer for server health.

---

## 3. Motif and glyph system

All glyphs are inline SVG (or plain CSS shapes) sized from tokens; no icon font, no raster assets, no animation required to understand them. Use `currentColor` by default. Unless noted, decorative instances are `aria-hidden="true"` and never the sole carrier of information.

### 3.1 CordialDrop

The one ownable mark. A solid drop with a slightly fuller belly and a crisp point; no outline, no highlight, no face, no gloss.

```svg
<svg viewBox="0 0 24 24" width="1em" height="1em" aria-hidden="true" focusable="false">
  <path fill="currentColor"
        d="M12 1.75C12 1.75 5.2 8.85 5.2 14.2C5.2 18 8.25 21.1 12 21.1S18.8 18 18.8 14.2C18.8 8.85 12 1.75 12 1.75Z"/>
</svg>
```

- **Geometry:** 24 × 24 viewBox; vertical axis x = 12; tip at y = 1.75; widest belly 13.6 units at y ≈ 14.2; bottom at y = 21.1. Fill only. Keep the path unchanged; do not rotate, outline, add gradients, or redraw as a water-drop icon from an icon set.
- **Sizes (tokens):** `--motif-drop-xs: 6px` (wordmark tittle on wordmarks ≥ 20 px; registration-code prefix on small labels), `--motif-drop-sm: 8px` (unread/new marker on channel rows and rail), `--motif-drop-md: 16px` (field prefix, list accents, folio lead), `--motif-drop-lg: 40px` (seal center, compact empty states), `--motif-drop-xl: 112px` (empty-state seal center / mobile poster watermark), poster watermark `clamp(128px, 18vw, 240px)`.
- **Colour:** `var(--color-drop)` — dark `#EE9EAE` (cordial-300, 8.43:1 on surface-1), light `#941634` (cordial-700, 8.52:1 on surface-1). On the app icon and fixed light paper, use `#941634` / `#B02042` directly via icon artwork, not theme tokens. Do not colour the Drop with warning honey, success green, or danger vermilion; it is brand, not status.
- **Use for:** wordmark tittle; unread indicator on channel rows/rail; "new" marker; registration-code field prefix; the Drop seal in Splash/empty states/auth poster watermark; app icon; tiny end-mark after a short folio line. It can also mark the active field index in forms.
- **Do not:** use as a bullet in body paragraphs; use as a presence dot; repeat it on every row/heading (once per region is the ceiling, unread markers excepted); place it on error/validation actions; animate it continuously except the subtle Splash settle (disabled under reduced motion).

### 3.2 The tittle — wordmark construction

- **Primary wordmark:** the string `Vımto` (dotless `ı`, U+0131) set in Fraunces 600, `font-variation-settings: "opsz" 96, "wght" 620, "SOFT" 70, "WONK" 1;`, tracking `-0.02em`, with one absolutely positioned `CordialDrop` over the dotless `ı` as its tittle. Accessible name is always **"Vimto"** (`aria-label="Vimto"` on the wordmark element, inner decorative glyphs `aria-hidden`). Font size: `--wordmark-size` default 28 px in the app header, 36–40 px on auth poster/splash. The tittle is `0.17em` square, centred on the `ı`'s advance (`left: 50%; transform: translateX(-50%)`), sitting at the top of the `ı` line box (`top: 0.01em`; optically nudge within ±0.02em against the real font at 20/28/40 px).
- **Colours:** wordmark letters use `var(--color-text-primary)`; tittle uses `var(--color-drop)` — cream letters with a cordial-light tittle on dark; ink letters with a Cordial-deep tittle on paper. Single-colour fallback: whole wordmark in one colour (used on the app icon and monochrome surfaces).
- **Fallback:** if a renderer lacks U+0131, render a normal `i` and overlay the tittle so it covers the font's dot; never ship the bare dot of the `i` as the brand mark.
- **Do not:** set the wordmark in Azeret Mono, add a tagline inside the wordmark lockup, add a ring around it, or pair it with a chat-bubble glyph.

### 3.3 CordialMeasure

A five-tick "measure" borrowed from cordial measures and tuner scales. It is the second motif and the system's only dynamic meter.

```svg
<svg viewBox="0 0 22 16" width="22" height="16" aria-hidden="true" focusable="false">
  <rect x="1"  y="9"  width="2" height="6"  rx="1" fill="currentColor"/>
  <rect x="5.5" y="5" width="2" height="10" rx="1" fill="currentColor"/>
  <rect x="10" y="1"  width="2" height="14" rx="1" fill="currentColor"/>
  <rect x="14.5" y="5" width="2" height="10" rx="1" fill="currentColor" opacity=".55"/>
  <rect x="19" y="9"  width="2" height="6"  rx="1" fill="currentColor" opacity=".55"/>
</svg>
```

- **Geometry:** ticks 2 px wide, 3 px gaps, heights 6 / 10 / 14 / 10 / 6 px, bottom-aligned; viewBox 22 × 16. In CSS it may be five inline `<span>`s with tokens `--motif-measure-tick-w`, `--motif-measure-gap`, and `--motif-measure-h1` / `h2` / `h3` (outer 6 px, inner 10 px, centre 14 px; outer heights mirror the inner pair); the inline SVG above is the reference artwork. Idle ticks may be dimmed to 55% opacity as drawn; active ticks fill outward from the centre with full opacity in honey.
- **States:** idle ticks use `--color-border-strong`; active ticks use `--color-presence-voice` (honey). Voice speaking level fills outward from the centre tick (3, then 2/4, then 1/5); reduced motion shows a static three-tick active pattern, no loop. Typing indicator uses three small Drops (4 px) in `--color-drop`, 800 ms opacity stagger, static 45% opacity under reduced motion.
- **Use for:** voice speaking meter on participant tiles/on-air strip, call overlay audio activity, typing indicator, Splash loading pulse (ticks sequence, static under reduced motion), decorative end-mark on empty-state folio and poster colophon. Always `aria-hidden`; meaning is carried by visible/screen-reader text ("Speaking", "Alex is typing…", "Restoring your session…").
- **Do not:** use as a rating/star replacement, progress bar with numbers, loading spinner on buttons (keep Lucide LoaderCircle/standard spinner), or a decorative animation on every card.

### 3.4 CordialSeal

A stamp-like circular seal used as a page mark in Splash and empty states.

- **Geometry:** outer circle with `1.5px solid var(--color-border-ink)`; an inner 1 px rule inset 4 px (`--color-border-subtle`); centred `CordialDrop` at 36% of seal diameter; below it a small `CordialMeasure` (22 × 16) with `--color-presence-voice` honey ticks on `md`/`lg`; on `sm` (40 px) omit the measure. Optional 8 short radial tick marks at 45° intervals around the ring for poster-scale `lg` only (not required for Phase 1).
- **Sizes:** `--motif-seal-sm: 40px`, `--motif-seal-md: 64px`, `--motif-seal-lg: 88px`. Material: `--color-bg-surface-2` fill with a hard offset print shadow — `--shadow-print-2` at `sm`, `--shadow-print-4` at `md`, `--shadow-print-5` at `lg` (never blurred, never glowing).
- **Use:** Splash above the wordmark (md), empty states in place of an icon disc (md/lg), poster watermark in outline-only form, auth slip corner stamp (sm, Drop only optional).
- **Do not:** put the seal on buttons, inside message rows, or inside a rounded card inside another card.

### 3.5 Measure rule, folio and index

- **Measure rule:** a 2 px × 16 px Cordial bar at the left, followed by a 1.5 px ink rule across the remaining width. Used under an overline section heading (channel groups, settings sections, poster footer), never as a left border on cards.
- **Folio:** small uppercase Azeret Mono line at the page foot/edge: e.g. `VIMTO · CORDIAL PRESS · No. 001`, `SHEET 01 — PRIVATE CELLAR`. It is decorative/ambient, muted text, no fake page numbers that imply pagination that does not exist. Auth poster: `PRIVATE CORDIAL · SMALL CIRCLE · EST. 2026`. App footer colophon uses real server/version text instead.
- **Index:** two-digit numbers in Azeret Mono `mono-sm` / `overline` placed before section names, field labels or list entries. Always `aria-hidden` when redundant with the adjacent visible label, so screen readers hear "Username", not "zero one Username". Indices renumber only for real order (01, 02, 03); no numbered "steps" on pages that are not sequential.

---

## 4. Material, shape and type rules

- **Two themes, one press.** Dark is warm ink (`#171411` canvas, `#1D1915` surface-1, `#27211B` surface-2, `#322A22` surface-3) — a night press proof. Light is oat paper (`#F4EEE3` canvas, `#FFFDF8` leaf, `#EDE5D6` impression) — a morning proof. Cordial red is the only chromatic brand ink; honey is the measure/voice/warning ink; green and teal are status only; vermilion is destructive/error only. See `DESIGN_TOKENS.md` §0.5 for the two-reds separation.
- **Outlines + offset, not blur.** Structural and interactive surfaces get crisp 1.5 px ink outlines (`--color-border-ink`: `#D6C8B3` dark / `#29221C` light) and hard offset print shadows (`--color-print-shadow`: `#7A6A5B` dark / `#29221C` light) at 0, 1, 2, 3, 5 px. On dark, the shadow is a lighter taupe "second ink pass" rather than a dark blur — that is what makes stamps read as printed on ink. No soft drop shadows except the optional video/call scrim; no glow, no blur, no glass.
- **Rules and spacing do the grouping.** 1 px/1.5 px rules separate rows and sections; cards are leaves (surface-1/surface-2), not rounded tiles nested inside tiles. Radii are small: 2 px (stamps/tags), 4 px (buttons, ruled inputs' code box, invitation slip, chips), 6 px (composer slip, tiles, toasts, menu), 8 px (dialogs), 10 px (bottom sheets/call cards). Full round is reserved for avatars, presence dots, the circular seal and circular call controls.
- **Typography:** Fraunces (already bundled, OFL 1.1) is no longer limited to the wordmark and empty states — it also sets the auth poster, community masthead and channel title, and page-level empty-state lines. UI body text stays platform-native (Segoe UI Variable/Roboto) at 14 px minimum, messages 16/24. **One accent face is added:** Azeret Mono (variable wght 100–900, Latin subset WOFF2 26,164 bytes ≈ 25.6 KB, SIL OFL 1.1, by Displaay / Martin Vácha; `@fontsource-variable/azeret-mono` v5.3.1) for overlines, indices, timestamps, counts, invite codes and technical hints. It is bundled locally with `font-display: swap`; no network font requests. Azeret Mono never sets paragraphs or message bodies.
- **Texture:** deterministic CSS **measure grid** only on poster and splash/empty backdrops: horizontal hairlines every 32 px (`--pattern-ledger-line`, 6% contrast) plus one vertical Cordial margin rule (`--pattern-margin-rule`, ≤ 28%) 24 px from the poster's text edge. No raster grain, no noise textures, no PNGs, no SVG filters. Message panes and forms stay on clean surfaces for legibility.
- **Motion:** 90 ms press (only transform + shadow), 140–180 ms hover/fade/sheet, 240 ms large overlay; one optional 360 ms "settle" (opacity + 4 px) for the Splash Drop, disabled under reduced motion. Voice measure ticks and typing drops are the only looping indicators. No parallax, bounce, confetti, or scroll-triggered reveals.

---

## 5. Signature screens at a glance

- **Splash / restore:** ink or paper field with a faint measure grid; `CordialSeal` (Drop + measure) above the wordmark; tagline in Fraunces display-sm; Azeret mono status line `RESTORING YOUR SESSION`; `CordialMeasure` tick loader; footer folio. Reduced motion: static.
- **Login / Register (desktop ≥ 1024):** two-leaf paste-up within ~1180 px: left ~58% poster (wordmark, giant stacked tagline, oversized Drop watermark and ledger grid, small colophon), right ~42% invitation slip (432 px) with 4 px radius, 1.5 px ink border, 5 px 5 px hard print shadow and a 4 px Cordial spine strip at the left edge (flat, not a shadowed bar). Slip header: `VIMTO CORDIAL Co. — INVITATION No. 01` overline + `RETURNING MEMBER` / `NEW MEMBER` stamp, Fraunces heading, UI subtitle. Fields: numbered overline labels, 1.5 px bottom rules; Registration code is a full stamp box with Drop prefix and monospace uppercase convenience; password keeps show/hide. Primary stamp button full width; switch line below. No generic centered card, no logo floating in space.
- **Android auth (< 768):** compact poster masthead (wordmark + Fraunces 28/34 two-line tagline + small drop seal, dark ink band or paper band with grid) above the slip (16 px side margins, 4 px radius, 3 px hard print shadow, 18–20 px padding); slip starts within the first viewport; fields 48 px/16 px text; primary button 48 px full width; safe-area insets respected.
- **Authenticated Phase 1 shell:** masthead header (wordmark left; user block right with 40 px outlined avatar, display name, `@username` in Azeret mono, tonal vermilion **Sign out** stamp); main is a two-leaf spread — **"You're in" membership leaf** (overline `MEMBERSHIP · PRIVATE CELLAR`, Fraunces heading, Drop watermark/seal, three numbered hairline rows with `Coming later` stamp badges) and **Profile slip** (overline `PROFILE · 01`, heading, ruled fields, mono `n / 280`, stamp buttons, inline status). Colophon footer: hairline top rule, mono server line + Retry, optional browser memory note. See `WIREFRAMES.md` §4.
- **Chat (future):** rail as numbered community plates (spine), sidebar as community masthead + numbered channel index, content masthead with Fraunces channel title and mono meta, ledger message rows, index-card composer, stamp hover actions, date/new rules. See `COMPONENTS.md` and `WIREFRAMES.md`.
- **Voice (future):** an **ON AIR** broadcast strip: tally/drop indicator + `ON AIR` in Azeret Mono honey when connected, channel name in Fraunces, participant count in mono, five-tick speaking meter; controls are circular stamp controls only on the overlay. Plain labels: "Join voice", "Disconnect", "Mute", "Deafen", "End call" remain unchanged.

---

## 6. Microcopy accent

The voice stays plain, warm and direct. Cordial Press adds typographic *framing*, not a new dialect. Standard controls keep standard words.

| Where | Allowed flourish | Keep plain / never |
|---|---|---|
| Poster / folio | `PRIVATE CORDIAL · SMALL CIRCLE · EST. 2026`, `INVITATION No. 01`, `RETURNING MEMBER`, `NEW MEMBER`, `SHEET 01` | No jokes inside form labels or buttons. |
| Splash | `RESTORING YOUR SESSION` (mono status line, plus "Restoring your session…" for assistive text) | Don't replace clear loading text with a riddle ("Pouring…" alone is not allowed). |
| Empty states | One short folio above the existing heading: `PLATE 01`, `FIRST PAGE`, `NO ONE YET` | Headline and body copy stay as specified in `UX_SPEC.md` §6.3. |
| Voice bar (future) | `ON AIR` overline above `Voice connected · 2 connected` | Buttons remain Join voice / Disconnect / Mute / Deafen; End call stays End call. |
| Toast/status | Existing messages unchanged; the mono overline around status is visual only. | Never rename Sign out, Create account, Sign in, Save changes, Delete, Kick, Rotate code. |
| Error copy | Existing plain copy; mono can show the field index/error code label only. | No whimsical copy for failures, permissions, or destructive consequences. |

Voice attributes: **dry, warm, unhurried, exact.** We write like a careful friend running a small members' club — "Ask the person who invited you for a code", "You're offline. Reconnect to send messages." We do not write like a brand campaign ("Unlock your circle", "Elevate your conversations") or like a novelty app.

---

## 7. Research notes & references (December 2026)

Studied mechanisms, not surfaces. None of these brands' assets, colours, typefaces under licence, or trade dress are reproduced.

| Reference | Mechanism observed | What Cordial Press borrows | What it deliberately does not borrow |
|---|---|---|---|
| **Teenage Engineering** (constraint as identity; monospaced labels; narrow palette; guide by Blake Crosley, `blakecrosley.com/guides/design/teenage-engineering`, search + article reviewed) | A small, strict palette and technical typography become a manifesto; labels/index numbers carry authority; limited space forces hierarchy. | Constrained colour roles, mono material labels, pragmatic numbering, visible structure. | All-mono body copy, literal hardware/skeuomorphic knobs, zero-radius everywhere, an orange-and-black industrial imitation, or their product imagery. |
| **Panic Playdate** (single mechanical hook "the crank"; limited yellow handheld; Made Good Designs notes, `madegooddesigns.com/playdate-brand-guidelines`, reviewed) | One physical idea repeated with confidence carries a whole identity; charm comes from restraint, not feature lists. | One recurring device — the Drop — plus a tactile press motion; a defined limited material world. | Handheld/toy aesthetics, novelty controls, Panic's yellow, or any Playdate trade dress. |
| **Letterboxd** (three-dot state glyph; serif titles + sans meta; uppercase section labels and 1-rule headers; dense content-first layout; `brands.nickharty.com/letterboxd`, fetched; search summaries) | A tiny repeatable glyph system can carry both brand and state; editorial labels/rules give rhythm without decoration; density works when hierarchy is type-led. | Glyph discipline (Drop/Measure/Seal), numbered mono indices, overline + rule section heads, serif/sans/mono role split, flat depth. | Cool blue-black palette, three coloured dots/stars/ratings, poster grids, their copy or any trade dress. |
| **Typography research 2025–2026** (Muzli "Font pairings 2026"; Web Almanac 2025 Fonts; gradiently.design "Monospace fonts in branding"; The Web Almanac/HTTP Archive notes on self-hosting) | A third, mono voice for metadata/dates/issue numbers is now a deliberate editorial signal; self-hosted variable fonts keep performance and identity local. | Azeret Mono as the material/meta face; local WOFF2 only, `font-display: swap`, system stack for UI reading text. | All-body mono, remote font CDNs, or a third display family. |
| **Anti-slop analysis** (Codex Design "AI UI design tells", updated Nov 2026; Superdesign "Why AI design looks generic", 2026; both read in full) | By late 2026 the "tasteful" warm-cream + serif + terracotta palette, eyebrows, numbered decorations and hairline-everything are themselves template signals; copying a formula becomes the next slop. | The guardrail habit: every motif has a job and a restricted vocabulary; structure is ink-first with dark primary, not a cream landing-page costume. | Any wholesale reference aesthetic. Warm paper is only the light theme; every number is real ordering; rules group real structure; no fades on scroll. |
| **Fonts:** Fraunces (`github.com/googlefonts/fraunces`, OFL 1.1, Undercase Type) and Azeret Mono (`@fontsource-variable/azeret-mono` v5.3.1, OFL 1.1, Displaay / Martin Vácha) | Characterful display serif + characterful mono, both local OFL variable fonts; UI body stays native. | Local WOFF2s: Fraunces Latin 121,016 bytes (~118 KB); Azeret Mono Latin 26,164 bytes (~25.6 KB). Ship both licenses with the fonts. | Inter/Space Grotesk/Poppins/Montserrat or proprietary fonts. |

---

## 8. Quick do / don't sheet

**Do**

- Let the Drop appear once per region as a mark/seal/unread; keep it solid, the exact path, and Cordial-coloured.
- Build every primary/secondary/destructive stamp from outline + hard offset shadow + 90 ms press. Keep **Send** rectangular with text; keep **Sign in / Create account / Sign out** labels unchanged.
- Use Azeret Mono only for overlines, indices, timestamps, counts, invite codes and technical hints; keep message/body text in the system UI face and Fraunces for mastheads/posters/seals text.
- Let the auth page read as a poster + invitation slip on desktop, and a compact masthead + slip on Android. Keep every field conventional and keyboard-accessible.
- Keep the interface quiet once inside: clean message pane, no pattern behind text, rules only where they separate real rows, whitespace for groups.
- Verify every colour pair with `DESIGN_TOKENS.md` §2; maintain focus visibility, 44 px touch targets, reduced-motion alternatives, and non-colour cues.

**Don't**

- Don't add more motifs. No second drop, no bottle/cup/chat-bubble illustrations, no mascots, no stickers, no washi tape, no faux stamps/random rotations.
- Don't put rule lines or numbered folios on things that are not ordered sections; don't label every paragraph.
- Don't use the brown/cream "artisanal" cliché: dark is warm ink, the accent is carmine Cordial red, and the serif appears in named display roles only.
- Don't blur shadows, add glow, gradients, glass, noise textures, grain PNGs, or animated background patterns.
- Don't convert standard controls into novelty objects: no custom password keyboards, no hidden send gestures, no drag-only controls, no icon-only primary auth actions.
- Don't set long text in Azeret Mono or Fraunces; don't use all-caps for sentences; don't use vermilion for brand or Cordial for destructive/error.
- Don't make the motif the only signal: unread Drop still needs accessible "unread" text; `ON AIR` still needs "Voice connected"; `Coming later` stamp still says why the row is disabled.
