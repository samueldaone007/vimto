# Vimto Design Tokens

**Status:** Phase 0/1 design baseline — Cordial Press signature system (auth + placeholder shell reconciled with Phase 1 implementation)  
**Direction:** **Cordial Press** — *a private cellar, set in ink; one drop, pressed by hand.* Warm ink/oat-paper neutrals, one deep cordial-red accent, stamp outlines + hard print shadows, numbered mono indices, Drop/Measure/Seal motifs, Fraunces + Azeret Mono display/meta roles, dark-first with complete light mapping. Full brand story: [`BRAND.md`](./BRAND.md).  
**Theme policy:** **Dark-first.** Dark is the default shipped experience. A complete light mapping is provided for a later theme option or explicit user choice; v1 ships dark and does not auto-switch unless the product enables it.  
**Authority:** This file is the single source of truth for the frontend's `tokens.css` reconciliation. Hex values, variable names, type roles, sizes, radii, shadows, motion, and z-index are normative.  
**Related:** `docs/design/UX_SPEC.md`, `docs/design/COMPONENTS.md`, `docs/design/WIREFRAMES.md`.

---

## 0. Visual direction & anti-slop guardrails

### 0.1 Signature direction: "Cordial Press"

Vimto is a fruit cordial: a small concentrate that becomes a whole drink when shared. **Cordial Press** is the ownable signature system built on that idea — *a private cellar, set in ink; one drop, pressed by hand.* Press means the fruit press, the printing press, and the thumb press on a button. The full brand story, motif geometry, voice and research notes live in **`docs/design/BRAND.md`**; this file is the normative token implementation.

1. **Warm ink and unbleached paper.** Dark surfaces are warm charcoal/brown-black (`#171411` canvas, `#1D1915` surface-1) with hue ≈ 30°, not pure black and not cool grey. Light surfaces are oat/paper neutrals (`#F4EEE3` canvas, `#FFFDF8` surface-1) with the same warm bias. All neutrals are hue 27–40° at low chroma; no cool-tinted neutrals.
2. **One deep red-fruit accent: "Cordial" (hue ≈ 346°).** A ruby-carmine red (`#B02042` dark solid, `#941634` light solid) is the only brand fill; `--color-drop` (`#EE9EAE` dark / `#941634` light) is the brand mark's ink. Cordial red appears on primary actions, selected navigation, links, the Drop mark, and focus — never as a gradient, glow, or decorative wash across large surfaces. Honey amber is a secondary functional hue used only for warning, in-voice presence and the Measure.
3. **Pressed, numbered, legible.** Every action is a **stamp**: 1.5 px ink outline + hard offset print shadow (no blur), with a 90 ms physical press (translate +2 px, shadow collapses). Communities, channels, form fields and phases carry real mono indices. **The Drop** (`CordialDrop`) is the tittle of the wordmark, the unread mark, the invite/code mark and the seal in empty states; **the Measure** (five ticks) is the only dynamic meter (voice/speaking/typing/Splash). Auth is a poster + invitation slip; the shell is a numbered ledger; messages are margin-and-body rows, never bubbles.
4. **Typography with three clear jobs.** Platform UI faces (Segoe UI Variable on Windows, Roboto on Android) carry all reading and form text. **Fraunces** (bundled variable serif, OFL 1.1) carries the wordmark, auth poster, community/channel mastheads, page empty states and the `You're in` heading. **Azeret Mono** (new bundled variable mono, OFL 1.1, 26,164-byte Latin WOFF2) carries overlines, indices, field numbering, timestamps, counts, invite codes and technical hints — never paragraphs or messages.

The flows, information architecture, copy, component inventory and accessibility behavior from the Phase 0/1 baseline are unchanged; Cordial Press restyles and recomposes them. Tokens are CSS-variable-ready and keep the three-tier architecture.

### 0.2 Research notes & references

Research was done in December 2026 (web search + direct page reads). These sources informed principles; no single product was copied.

| Source | What we took from it |
|---|---|
| Superdesign, "Why AI Design Looks Generic (2026)" — `superdesign.dev/blog/why-ai-design-looks-generic` (read in full) | Names "distributional convergence": without an explicit point of view, output collapses to the statistical average (generic sans, synthetic gradient accent, centered hero, identical cards). The fix is a committed direction pinned in a reusable spec, not more adjectives. |
| Codex Design, "AI UI design tells, and how to avoid them" (updated 21 Nov 2026) — `codexdesign.io/guides/ai-ui-design-tells` (read in full) | Catalog of first-wave tells (synthetic gradients, glass/glow, emoji icons, uniform rounded cards, no type contrast, filler copy) **and second-wave tells** now flagged in late 2026: warm-cream + serif + terracotta templates, near-black with one acid accent, hairline-everything, eyebrow labels, monospace labels, fade-in on everything. Any anti-slop fix becomes the next default when applied as a formula. |
| OpenDesign, "Discord design system" — `open-design.ai/plugins/design-system-discord` (read in full) | Chat-app norms: dark-first comfort, three-step surface hierarchy, a single accent reserved for CTAs/brand/affordances, **16 px message body with density from spacing/line-height rather than shrinking type**, weight-based hierarchy, fixed rail 72 / sidebar 240 / member list 240. |
| Search summaries of Slack/Linear design teardowns (Refero Styles; BuildMVPFast, 2026) and Discord/Teams typography comparisons | Quiet chrome around content, concentrated accent moments, keyboard-first desktop use, warm/humanist UI sans and platform-native typography. Treated as directional, not as specs. |
| 2026 UI trend round-ups (Tubik, daisyUI trends, AYDesign, WeAndTheColor) | The strongest current work favors clarity with signature: editorial type and structure carrying identity, warm earth/neutral palettes, and restrained motion — while the same warm-cream/serif/terracotta combination is already becoming a template. |
| Fraunces sources: `github.com/googlefonts/fraunces`, `lucky.graphics/asset/fraunces-variable-serif`, `fontalternatives.com/fonts/fraunces`, npm `@fontsource-variable/fraunces@5.3.2` (metadata + `npm pack --dry-run`) | OFL 1.1 license; four axes (`opsz` 9–144, `wght` 100–900, `SOFT` 0–100, `WONK` 0–1); Latin full-axis normal WOFF2 is 121,016 bytes (~118 KB). |
| **Cordial Press identity research (Dec 2026)** — Teenage Engineering (constraint as identity, mono labels, narrow palette; Blake Crosley guide, fetched in full); Panic Playdate (single "crank" hook, single-palette design object; Made Good Designs, fetched in full); Letterboxd DESIGN.md (three state-carrying dots, serif title + sans meta, uppercase labels + 1-rule section headings, dense flat layout; `brands.nickharty.com/letterboxd`, fetched in full); typography trend notes (Muzli 2026, gradiently.design monospace-in-branding, Web Almanac 2025) | **Borrowed mechanisms:** one recurring physical idea (Drop), strict ink/paper palette, mono index labels as material, hard offset print shadows + press motion, numbered editorial sectioning, glyph discipline. **Explicitly not borrowed:** any existing brand's colours, dots, mascots, trade dress, all-mono body copy, or novelty hardware controls. Full table in `BRAND.md` §7. |
| Azeret Mono sources: `@fontsource-variable/azeret-mono@5.3.1` (npm metadata + `npm pack --dry-run`), OFL font records (`oflfonts.com/fonts/azeretmono`, Google Fonts) | OFL 1.1, variable `wght` 100–900, normal style; Latin WOFF2 `azeret-mono-latin-wght-normal.woff2` is 26,164 bytes (~25.6 KB). Used only for overline/mono roles; ship its `OFL.txt`. |

### 0.3 Chat / community app norms adopted (desktop + Android)

- **Content-first density.** Messages are the product. Chrome stays quiet: rail, sidebar, header, composer. No dashboard-style cards inside chat. Message body is 16 px with 24 px line-height; density comes from 2–8 px row spacing, not 12–13 px text.
- **Warm ink/paper surfaces; no cool cast.** Hierarchy comes from small surface-value steps (rail darkest, chat mid, raised leaves lighter) plus 1 px/1.5 px ink rules. Depth is hard offset print shadows on stamps and floating layers; no blur, glass, or glow.
- **One chromatic accent.** Cordial red marks primary action, active navigation, unread/selected state, the Drop mark, and focus. Status colors (green, honey, vermilion, teal) carry meaning only; they are never decorative.
- **Quiet chrome, printed structure.** Channel names, buttons, and tabs are secondary/primary text on neutral surfaces; identity comes from numbered index labels, ruled slips, margin timestamps and mastheads — not from gradient headers, glass panels, or glowing dividers.
- **UI type stays native; accents do identity work.** Windows 11 gets Segoe UI Variable; Android gets Roboto. Azeret Mono (local, 25.6 KB) sets overline/index/timestamp roles; Fraunces (local, 118 KB) sets poster/wordmark/masthead/empty-state display roles. No network font requests.
- **Touch and keyboard are peers.** Desktop uses hover/focus affordances, keyboard shortcuts, and compact 36–40 px stamp controls; Android uses ≥44 px targets, bottom sheets, 16 px inputs and 48 px primary stamps. Both share the same tokens and copy.
- **Pressed shape and motion.** 4 px radius on buttons/fields/code boxes and slips, 6 px on composer/tiles/menus, 8–10 px on dialogs/sheets; full circle only for avatars, presence dots, the seal and overlay controls. Press motion is 90 ms; other motion 140–240 ms and disabled under reduced motion.

### 0.4 Do / Don't guardrails

**Do**

- Start every screen in grayscale: hierarchy must work through surface tint, spacing, weight, and size before Cordial red is added.
- Use **Cordial red as a fill only** on the primary action per region (Join voice, Sign in, Accept, Send when active, Join with code, active tab indicator, selected rail marker, link text, focus ring), and as the Drop mark (`--color-drop`).
- Use **vermilion tonal treatments + icon + explicit verb** for destructive actions, reserving solid vermilion for the final destructive commitment (End call while active, Delete/Kick/Rotate confirm).
- Keep dark surfaces warm and layered: `#171411 → #1D1915 → #27211B → #322A22`. Use spacing and 1 px/1.5 px ink rules for structure; stamps and floating layers get hard offset print shadows (`--shadow-print-*`), never blurred ones.
- **Use the three type jobs:** Fraunces for wordmark, auth poster lines, community/channel mastheads, page empty-state headings and major headings; the system UI stack for all reading, labels, fields and buttons; Azeret Mono for overlines, indices, field numbers, timestamps, counts, invite codes and hints. Set Fraunces with explicit optical-size/wonk axes.
- **Use the three motifs and stop there:** `CordialDrop` (tittle, unread/new mark, registration-code prefix, seal, app icon), `CordialMeasure` (only dynamic meter: voice/speaking/typing/Splash), `CordialSeal` (Splash + empty states). Use one icon family (Lucide outline, 1.5–1.75 px strokes at 16–24 px) for everything else and pair every status icon with a text label.
- **Build every action as a stamp:** `radius-sm` 4 px, 1.5 px `border-ink`, hard print shadow 3 px 3 px 0; hover −1 px/lift shadow 4 px; active press +2 px with shadow 0 in 90 ms. Disabled stamps lose shadow and outline.
- **Number only real order:** communities, channels, sequential form fields, sequential upcoming-phase rows. Keep indices `aria-hidden` when the adjacent label already names the thing.
- Keep surfaces quiet once inside message panes; measure-grid texture belongs to auth poster, Splash and empty backdrops only. Keep transitions ≤ 240 ms on transform/opacity/color; honor `prefers-reduced-motion`; never animate every section in.

**Don't**

- **No cool synthetic gradient accents** (the conventional default-AI red-blue gradient family) and **no cool red-blue hue as brand or as a neutral tint**. Neutrals must stay warm (hue 27–40°) or neutral; dark surfaces stay warm charcoal, never pure black or cool black.
- **No neon glow, colored/blurred shadows, gradient text, gradient buttons, glassmorphism, blurred orbs, decorative blobs, raster grain/noise textures, or stock 3D shapes.** Print shadows are hard-edged offset solid rectangles, never blur.
- **No emoji as icons**, no mixed outline/filled icon sets, no icon fonts. The only non-Lucide glyphs are the three Cordial Press motifs (Drop, Measure, Seal).
- **No pill-shaped buttons, tabs, inputs, or badges.** Buttons and tags use 2–4 px radii; avatars, presence dots, the circular seal, and call-overlay circular controls are the only `radius-full` elements. Count badges are compact rectangles (`radius-xs` 2 px), not pills.
- **No cards inside cards**, no decorative left-border "accent cards", no three-identical-feature-card rhythm. A poster + invitation slip, or the two leaves of the Phase 1 shell, sit directly on the canvas; do not wrap every region in another rounded card. No random tag rotations, stickers, washi tape, or faux postage.
- **No template display sans** (Inter, Space Grotesk, Poppins, Montserrat), no second display serif, and no all-mono body copy. Azeret Mono is a material/meta accent, not a reading face.
- **Avoid the late-2026 "tasteful warm" template:** cream canvas + serif headlines + terracotta accent + italic emphasis + hairline-everything. Cordial Press is ink-first dark, carmine-red (not terracotta), uses Fraunces only in named display roles, and makes every rule and number carry structural meaning.
- **No motif inflation:** no second drop variant, bottle/cup/chat illustrations, mascots, or icon-pack substitutions for the Drop. Never use a Drop as a presence dot, bullet in body text, or error/action marker; never use vermilion for the Drop.
- **No decorative gradients.** The only gradients allowed are neutral ink scrims needed for video/call control legibility (black-to-transparent, never colored) and optional 1 px-fade scroll edges; never on brand surfaces.
- **No motion for decoration:** no bouncing buttons, elastic hovers, parallax, looping skeleton shimmer, or fade-in-on-everything.
- **No accent color doing double duty.** Cordial red never means error or destruction; vermilion never means primary action. Never rely on hue alone: every destructive action carries an icon plus an explicit verb, and every confirmation names the object.
- **No cool- or grey-tinted "dark mode" shortcuts.** Do not derive dark surfaces by inverting light values or by adding opacity to text colors.

### 0.5 The two reds: keeping Cordial distinct from destructive/error

Both families sit on the warm side of the color wheel, so they are separated by **hue, treatment, iconography, wording, and state**, not by hue alone.

| Aspect | Cordial (brand / primary) | Vermilion (destructive / error) |
|---|---|---|
| Hue family | ≈ 346° ruby-carmine; RGB red channel dominant with a slight blue-red edge | ≈ 9–12° orange-red; clearly warmer, brick/ember bias |
| Typical dark fill | `#B02042` with white text (6.71:1) | Tonal: `#3D1B12` subtle bg + `#F59E82` fg + `#8A2817` border; solid only at final confirm `#A8321D` (6.69:1 white) |
| Typical light fill | `#941634` with white text (8.67:1) | Tonal: `#FDE4DA` bg + `#8A2817` fg + `#FAC6B5` border; solid only at final confirm `#A8321D` |
| Shape/treatment | Filled Cordial **stamp** (1.5 px ink outline + hard print shadow), active tab underline, rail indicator, selected row tint, text link | Tonal vermilion **stamp** with 1.5 px danger-fg outline, icon + verb at entries; solid vermilion stamp only in confirm dialogs and End call while active |
| Icon + label | Plain verb + optional neutral icon | Always paired with Trash2 / PhoneOff / UserMinus / RotateCw and an explicit verb ("Delete community", "End call", "Kick member", "Rotate code") |
| Where it may appear | Primary CTAs, links, focus ring (light), selected nav, unread indicator, speaking accent, brand mark | Error messages/inline alerts, destructive menu items, danger-zone card, destructive confirms, decline/end-call controls |
| Never | Error text, danger zones, validation, delete/kick actions, negative counts | Primary submit/accept/join buttons, links, active tabs, decorative accents |

**Why this holds up:** Cordial is a filled, cool-leaning carmine; destructive entry points are tonal/outlined, warmer vermilion, and always carry a destructive icon + explicit verb. Even in grayscale, the two differ by treatment (solid brand call-to-action vs. outlined/tonal destructive control) and by wording. People with red-green color-vision differences still get icon + label + placement cues. Focus ring on dark uses warm paper (`#F4EEE3`), so focus is never confused with either red. All pairs below meet WCAG 2.2 AA in both themes.

---

## 1. Token architecture

| Tier | Purpose | Naming pattern | Example | Consumers |
|---|---|---|---|---|
| **1. Primitive** | Raw context-free palette steps, spacing, radii, durations. | `--primitive-{family}-{step}` | `--primitive-cordial-600: #B02042` | Only semantic/component tokens |
| **2. Semantic** | Theme-dependent roles and decisions. | `--color-{role}`, `--space-{step}`, `--radius-{size}`, `--font-*` | `--color-bg-surface-1` (dark `#1D1915`, light `#FFFDF8`) | Components and layouts |
| **3. Component** | Optional per-component decisions. | `--{component}-{part}-{state}` | `--button-primary-bg: var(--color-brand-solid)` | That component only |

**Rules**

- Components consume semantic or component tokens; primitives never appear directly in component styles.
- Theme switching happens only at the semantic layer (plus component overrides explicitly listed). Structure, spacing, radii, and motion do not change between themes.
- No raw hex values in component code. The only place hex literals live is the token declaration (`tokens.css` or equivalent) generated from this document.
- Opacity is reserved for scrims and subtle non-text washes; text colors are opaque so contrast is deterministic.
- Every contrast ratio below was computed with the WCAG 2.x relative-luminance formula (sRGB linearization, (L1+0.05)/(L2+0.05)), rounded to two decimals. ≥ 4.50:1 passes AA normal text; ≥ 3.00:1 passes AA large text and non-text UI components.

---

## 2. Color

### 2.1 Brand scale — "Cordial" (ruby-carmine red, hue ≈ 346°)

| Primitive token | Hex | Role |
|---|---|---|
| `--primitive-cordial-50` | `#FDF4F4` | Pale tint (hover wash on light selected rows only if needed) |
| `--primitive-cordial-100` | `#FBE4E7` | Light brand-subtle / selected background |
| `--primitive-cordial-200` | `#F6C8CF` | Brand text/icons and soft accents on dark surfaces |
| `--primitive-cordial-300` | `#EE9EAE` | Dark brand indicator, speaking accent, light brand border |
| `--primitive-cordial-400` | `#E16B82` | Decorative/illustrative accent only |
| `--primitive-cordial-500` | `#CD3D5B` | **Dark brand hover** (white 4.76:1) |
| `--primitive-cordial-600` | `#B02042` | **Dark brand solid** (white 6.71:1) |
| `--primitive-cordial-700` | `#941634` | **Light brand solid/text**, dark brand active, light focus ring (white 8.67:1) |
| `--primitive-cordial-800` | `#7B122D` | Light brand hover (white 10.68:1) |
| `--primitive-cordial-900` | `#631028` | Light brand active (white 12.84:1) |
| `--primitive-cordial-950` | `#45101E` | Deep cordial edge shade (app-icon border/depth if needed) |
| `--primitive-cordial-975` | `#35181D` | **Dark brand-subtle / selected background** (wine-brown ink, warm) |

### 2.2 Neutral scale — "Oat & Ash" (warm, low-chroma; hue ≈ 27–40°)

| Primitive token | Hex | Role |
|---|---|---|
| `--primitive-neutral-0` | `#FFFFFF` | Pure white, text/icons on Cordial and solid status fills |
| `--primitive-neutral-10` | `#FFFDF8` | Light surface-1 (warm paper white) |
| `--primitive-neutral-25` | `#FBF7EF` | Light sunken (inputs/wells) |
| `--primitive-neutral-50` | `#F4EEE3` | Dark primary text; light canvas; dark focus ring; dark tooltip bg |
| `--primitive-neutral-100` | `#EDE5D6` | Light surface-2 |
| `--primitive-neutral-125` | `#EBE2D2` | Light hover wash |
| `--primitive-neutral-150` | `#E3D9C7` | Light surface-3 / pressed |
| `--primitive-neutral-200` | `#D6C8B3` | Dark secondary text; light default border |
| `--primitive-neutral-300` | `#C0B19B` | Stage secondary text (on dark stage) |
| `--primitive-neutral-400` | `#A79782` | Dark muted text, dark offline presence |
| `--primitive-neutral-450` | `#877664` | **Dark interactive border (strong)** |
| `--primitive-neutral-500` | `#7A6A5B` | **Light interactive border (strong)**, dark border-inverse |
| `--primitive-neutral-600` | `#63564A` | Light muted text / offline presence |
| `--primitive-neutral-700` | `#4E433A` | Light secondary text; dark default border |
| `--primitive-neutral-800` | `#393029` | Dark subtle border; light tooltip background |
| `--primitive-neutral-850` | `#322A22` | Dark surface-3 / skeleton |
| `--primitive-neutral-875` | `#2E2720` | Dark hover wash |
| `--primitive-neutral-900` | `#29221C` | Light primary text; dark pressed wash |
| `--primitive-neutral-925` | `#27211B` | Dark surface-2 |
| `--primitive-neutral-950` | `#1D1915` | Dark surface-1 |
| `--primitive-neutral-975` | `#171411` | Dark canvas |
| `--primitive-neutral-1000` | `#11100D` | Dark sunken / stage backdrop |

### 2.3 Status scales

**Green — success & online presence**

| Token | Hex | Token | Hex |
|---|---|---|---|
| `--primitive-green-50` | `#EFF9F2` | `--primitive-green-500` | `#2F9F63` |
| `--primitive-green-100` | `#D9F1E0` | `--primitive-green-600` | `#1F8050` |
| `--primitive-green-200` | `#B0E2C2` | `--primitive-green-700` | `#196642` |
| `--primitive-green-300` | `#7FD3A0` | `--primitive-green-800` | `#145237` |
| `--primitive-green-400` | `#4DBE7E` | `--primitive-green-900` | `#0F2A1D` |
| `--primitive-green-950` | `#0A1D14` | | |

**Honey — warning & in-voice presence**

| Token | Hex | Token | Hex |
|---|---|---|---|
| `--primitive-honey-50` | `#FEF8E7` | `--primitive-honey-500` | `#D08B16` |
| `--primitive-honey-100` | `#FCEDC8` | `--primitive-honey-600` | `#9A600A` |
| `--primitive-honey-200` | `#F8DA97` | `--primitive-honey-700` | `#85520A` |
| `--primitive-honey-300` | `#F2C15C` | `--primitive-honey-800` | `#68400A` |
| `--primitive-honey-400` | `#E8A93A` | `--primitive-honey-900` | `#30240E` |
| `--primitive-honey-950` | `#20180A` | | |

**Vermilion — danger, destructive actions, errors**

| Token | Hex | Token | Hex |
|---|---|---|---|
| `--primitive-vermilion-50` | `#FEF4EF` | `--primitive-vermilion-600` | `#C04324` |
| `--primitive-vermilion-100` | `#FDE4DA` | `--primitive-vermilion-700` | `#A8321D` |
| `--primitive-vermilion-150` | `#FBD5C7` | `--primitive-vermilion-800` | `#8A2817` |
| `--primitive-vermilion-200` | `#FAC6B5` | `--primitive-vermilion-850` | `#6F2012` |
| `--primitive-vermilion-300` | `#F59E82` | `--primitive-vermilion-875` | `#4A2015` |
| `--primitive-vermilion-400` | `#E97454` | `--primitive-vermilion-900` | `#3D1B12` |
| `--primitive-vermilion-500` | `#D95333` | `--primitive-vermilion-950` | `#2A120C` |

**Teal — info & in-call presence**

| Token | Hex | Token | Hex |
|---|---|---|---|
| `--primitive-teal-50` | `#EFF8F9` | `--primitive-teal-500` | `#288894` |
| `--primitive-teal-100` | `#D6EEF1` | `--primitive-teal-600` | `#1D6D7A` |
| `--primitive-teal-200` | `#AEDCE2` | `--primitive-teal-700` | `#1A5965` |
| `--primitive-teal-300` | `#7AC3CC` | `--primitive-teal-800` | `#154852` |
| `--primitive-teal-400` | `#48A6B2` | `--primitive-teal-900` | `#10282E` |
| `--primitive-teal-950` | `#0A1A1E` | | |

### 2.4 Semantic color tokens (dark default + light mapping)

#### Surfaces

| CSS variable | Dark value | Light value | Usage |
|---|---|---|---|
| `--color-bg-canvas` | `#171411` (`neutral-975`) | `#F4EEE3` (`neutral-50`) | App background, gaps, auth screens |
| `--color-bg-sunken` | `#11100D` (`neutral-1000`) | `#FBF7EF` (`neutral-25`) | Inputs, wells, code/invite fields, rail background |
| `--color-bg-surface-1` | `#1D1915` (`neutral-950`) | `#FFFDF8` (`neutral-10`) | Sidebar, content surface, base rows, cards |
| `--color-bg-surface-2` | `#27211B` (`neutral-925`) | `#EDE5D6` (`neutral-100`) | Raised slips, modals, secondary buttons, sheet surface |
| `--color-bg-surface-3` | `#322A22` (`neutral-850`) | `#E3D9C7` (`neutral-150`) | Pressed controls, skeleton, selected secondary control |
| `--color-bg-hover` | `#2E2720` (`neutral-875`) | `#EBE2D2` (`neutral-125`) | Hover wash for ghost controls and rows on canvas/surface-1 |
| `--color-bg-pressed` | `#29221C` (`neutral-900`) | `#E3D9C7` (`neutral-150`) | Pressed wash for ghost controls |
| `--color-bg-selected` | `#35181D` (`cordial-975`) | `#FBE4E7` (`cordial-100`) | Selected channel / rail background (paired with indicator + text change) |
| `--color-bg-overlay` | `rgba(12, 9, 7, 0.74)` | `rgba(41, 32, 25, 0.44)` | Scrim behind modals, sheets, drawers |
| `--color-bg-tooltip` | `#F4EEE3` (`neutral-50`) | `#393029` (`neutral-800`) | Tooltip surface (inverse of theme) |
| `--color-bg-skeleton` | `#322A22` (`neutral-850`) | `#E3D9C7` (`neutral-150`) | Loading skeleton fill |
| `--color-bg-danger-subtle-hover` | `#4A2015` (`vermilion-875`) | `#FBD5C7` (`vermilion-150`) | Hover on tonal danger-outline buttons |

**Context rule:** hover on `surface-2` uses `surface-3`; hover on `surface-1`/canvas uses `--color-bg-hover`. Selected navigation uses `--color-bg-selected` plus the brand indicator and readable text, never tint alone.

#### Stage (call/video overlay) — fixed tokens, identical in both themes

| CSS variable | Value | Usage |
|---|---|---|
| `--color-stage-bg` | `#11100D` (`neutral-1000`) | Full-screen call/video backdrop; stays dark in light theme for video legibility |
| `--color-stage-surface` | `rgba(39, 33, 27, 0.82)` | Incoming/outgoing card and control dock on stage; use `#27211B` opaque fallback |
| `--color-stage-text` | `#F4EEE3` (`neutral-50`) | Primary text on stage (16.48:1) |
| `--color-stage-text-secondary` | `#D6C8B3` (`neutral-200`) | Status text on stage (11.57:1) |
| `--color-stage-text-muted` | `#C0B19B` (`neutral-300`) | Timer/secondary labels on stage (9.06:1) |
| `--color-stage-border` | `rgba(244, 238, 227, 0.16)` | Hairline around stage controls |
| `--color-stage-scrim` | `linear-gradient(to bottom, rgba(17, 16, 13, 0.72), rgba(17, 16, 13, 0) 32%, rgba(17, 16, 13, 0) 62%, rgba(17, 16, 13, 0.86))` | Functional neutral ink scrim for video header/controls legibility only |
| `--color-stage-focus` | `#F4EEE3` | Focus ring on stage |

#### Text

| CSS variable | Dark value | Light value | Usage |
|---|---|---|---|
| `--color-text-primary` | `#F4EEE3` (`neutral-50`) | `#29221C` (`neutral-900`) | Headings, message bodies, names, primary labels |
| `--color-text-secondary` | `#D6C8B3` (`neutral-200`) | `#4E433A` (`neutral-700`) | Supporting copy, timestamps, default channel labels, captions |
| `--color-text-muted` | `#A79782` (`neutral-400`) | `#63564A` (`neutral-600`) | Placeholders, helper text, disabled labels, tombstones, offline presence text |
| `--color-text-on-brand` | `#FFFFFF` (`neutral-0`) | `#FFFFFF` (`neutral-0`) | Text/icons on Cordial solid, danger solid, solid status fills |
| `--color-text-on-status` | `#FFFFFF` (`neutral-0`) | `#FFFFFF` (`neutral-0`) | Alias for text/icons on solid status fills |
| `--color-text-brand` | `#F6C8CF` (`cordial-200`) | `#941634` (`cordial-700`) | Links, active nav labels, brand icons on surfaces |
| `--color-text-tooltip` | `#1D1915` (`neutral-950`) | `#FFFDF8` (`neutral-10`) | Text on `--color-bg-tooltip` |
| `--color-text-disabled` | `#A79782` (`neutral-400`) | `#63564A` (`neutral-600`) | Disabled labels (paired with disabled surface/attribute) |
| `--color-text-inverse` | `#1D1915` (`neutral-950`) | `#FFFDF8` (`neutral-10`) | Text/icons on inverse surfaces where a component needs it |

#### Brand

| CSS variable | Dark value | Light value | Usage |
|---|---|---|---|
| `--color-brand-solid` | `#B02042` (`cordial-600`) | `#941634` (`cordial-700`) | Primary buttons, key toggles/active indicators |
| `--color-brand-solid-hover` | `#CD3D5B` (`cordial-500`) | `#7B122D` (`cordial-800`) | Hover on brand solid |
| `--color-brand-solid-active` | `#941634` (`cordial-700`) | `#631028` (`cordial-900`) | Pressed brand solid |
| `--color-brand-text` | `#F6C8CF` (`cordial-200`) | `#941634` (`cordial-700`) | Brand-colored text and icons on non-solid surfaces |
| `--color-brand-on-solid` | `#FFFFFF` (`neutral-0`) | `#FFFFFF` (`neutral-0`) | Foreground on Cordial solid |
| `--color-brand-subtle-bg` | `#35181D` (`cordial-975`) | `#FBE4E7` (`cordial-100`) | Subtle brand callouts, selected backgrounds |
| `--color-brand-border` | `#941634` (`cordial-700`) | `#EE9EAE` (`cordial-300`) | Decorative border on brand-subtle containers |
| `--color-brand-indicator` | `#EE9EAE` (`cordial-300`) | `#941634` (`cordial-700`) | Unread/active rail indicators, speaking accent, accent text on dark |

#### Borders and dividers

| CSS variable | Dark value | Light value | Usage |
|---|---|---|---|
| `--color-border-subtle` | `#393029` (`neutral-800`) | `#E3D9C7` (`neutral-150`) | Hairlines, pane separators, list dividers |
| `--color-border-default` | `#4E433A` (`neutral-700`) | `#D6C8B3` (`neutral-200`) | Decorative card borders, secondary button borders |
| `--color-border-strong` | `#877664` (`neutral-450`) | `#7A6A5B` (`neutral-500`) | Interactive boundaries needing ≥ 3:1 (text inputs, code fields, outlined controls) |
| `--color-border-focus` | `#F4EEE3` (`neutral-50`) | `#941634` (`cordial-700`) | 2 px focus outline |
| `--color-border-inverse` | `#7A6A5B` (`neutral-500`) | `#877664` (`neutral-450`) | Dividers on dark stage/floating media when needed |

> `border-subtle` and `border-default` are intentionally low-contrast decorative dividers. Any border that is the only visual indicator of an interactive control's boundary must use `--color-border-strong` (≥ 3:1 against adjacent surfaces in both themes).

#### Status semantics

| CSS variable | Dark value | Light value | Usage |
|---|---|---|---|
| `--color-success-fg` | `#7FD3A0` (`green-300`) | `#196642` (`green-700`) | Success text/icons on subtle or normal surfaces |
| `--color-success-bg-subtle` | `#0F2A1D` (`green-900`) | `#D9F1E0` (`green-100`) | Success callouts/chips |
| `--color-success-border` | `#145237` (`green-800`) | `#B0E2C2` (`green-200`) | Border on success subtle containers |
| `--color-success-solid` | `#1F8050` (`green-600`) | `#196642` (`green-700`) | Success solid fills with white text |
| `--color-success-solid-hover` | `#196642` (`green-700`) | `#1F8050` (`green-600`) | Hover |
| `--color-success-solid-active` | `#145237` (`green-800`) | `#145237` (`green-800`) | Pressed |
| `--color-warning-fg` | `#F2C15C` (`honey-300`) | `#85520A` (`honey-700`) | Warning/offline banner text and icon |
| `--color-warning-bg-subtle` | `#30240E` (`honey-900`) | `#FCEDC8` (`honey-100`) | Offline/reconnecting banner, warning callouts |
| `--color-warning-border` | `#68400A` (`honey-800`) | `#F8DA97` (`honey-200`) | Warning container border |
| `--color-warning-solid` | `#9A600A` (`honey-600`) | `#85520A` (`honey-700`) | Warning solid fills with white text |
| `--color-warning-solid-hover` | `#85520A` (`honey-700`) | `#9A600A` (`honey-600`) | Hover |
| `--color-warning-solid-active` | `#68400A` (`honey-800`) | `#68400A` (`honey-800`) | Pressed |
| `--color-danger-fg` | `#F59E82` (`vermilion-300`) | `#8A2817` (`vermilion-800`) | Error text, validation messages, destructive icons/text |
| `--color-danger-bg-subtle` | `#3D1B12` (`vermilion-900`) | `#FDE4DA` (`vermilion-100`) | Error callouts, tonal destructive buttons, danger zone |
| `--color-danger-bg-subtle-hover` | `#4A2015` (`vermilion-875`) | `#FBD5C7` (`vermilion-150`) | Hover on tonal destructive buttons |
| `--color-danger-border` | `#8A2817` (`vermilion-800`) | `#FAC6B5` (`vermilion-200`) | Danger container border / tonal destructive button border |
| `--color-danger-solid` | `#A8321D` (`vermilion-700`) | `#A8321D` (`vermilion-700`) | Final destructive commitment buttons (Delete/Kick/Rotate confirm, End call active) |
| `--color-danger-solid-hover` | `#C04324` (`vermilion-600`) | `#8A2817` (`vermilion-800`) | Hover |
| `--color-danger-solid-active` | `#8A2817` (`vermilion-800`) | `#6F2012` (`vermilion-850`) | Pressed |
| `--color-info-fg` | `#7AC3CC` (`teal-300`) | `#1A5965` (`teal-700`) | Info text/icons |
| `--color-info-bg-subtle` | `#10282E` (`teal-900`) | `#D6EEF1` (`teal-100`) | Info callouts |
| `--color-info-border` | `#154852` (`teal-800`) | `#AEDCE2` (`teal-200`) | Info container border |
| `--color-info-solid` | `#1D6D7A` (`teal-600`) | `#1A5965` (`teal-700`) | Info solid fills with white text |
| `--color-info-solid-hover` | `#1A5965` (`teal-700`) | `#154852` (`teal-800`) | Hover |
| `--color-info-solid-active` | `#154852` (`teal-800`) | `#10282E` (`teal-900`) | Pressed |

#### Presence

| CSS variable | Dark value | Light value | Companion icon/shape | Text label |
|---|---|---|---|---|
| `--color-presence-online` | `#7FD3A0` (`green-300`) | `#196642` (`green-700`) | Filled dot with check/center cutout | "Online" |
| `--color-presence-offline` | `#A79782` (`neutral-400`) | `#63564A` (`neutral-600`) | Hollow ring | "Offline" |
| `--color-presence-voice` | `#F2C15C` (`honey-300`) | `#85520A` (`honey-700`) | Speaker glyph in circle | "In voice" |
| `--color-presence-call` | `#7AC3CC` (`teal-300`) | `#1A5965` (`teal-700`) | Phone handset glyph in circle | "In a call" |
| `--color-presence-ring` | `#1D1915` (`neutral-950`) | `#FFFDF8` (`neutral-10`) | Cutout ring around avatar presence badges | — |
| `--color-presence-speaking` | `#EE9EAE` (`cordial-300`) | `#941634` (`cordial-700`) | Speaking tile ring; static under reduced motion | "Speaking" |

Presence label text uses `--color-text-secondary` so text contrast never depends on the status hue; the colored dot/icon is always paired with a text label and distinct shape. Mute/deafen never change presence.

#### Focus

| CSS variable | Dark value | Light value | Usage |
|---|---|---|---|
| `--color-focus-ring` | `#F4EEE3` (`neutral-50`) | `#941634` (`cordial-700`) | Focus outline color |
| `--focus-ring-width` | `2px` | `2px` | Outline width |
| `--focus-ring-offset` | `2px` | `2px` | Gap between control and ring |
| `--focus-ring` (shorthand) | `2px solid var(--color-focus-ring)` | same | `outline: var(--focus-ring); outline-offset: var(--focus-ring-offset);` |

For controls whose outline may be clipped by an overflow container, use `box-shadow: 0 0 0 2px var(--color-bg-canvas), 0 0 0 4px var(--color-focus-ring)`. Never remove focus visibility.

#### Signature ink, Drop, print shadow, and pattern tokens

| CSS variable | Dark value | Light value | Usage |
|---|---|---|---|
| `--color-border-ink` | `#D6C8B3` (`neutral-200`) | `#29221C` (`neutral-900`) | **1.5 px stamp/leaf outline:** buttons, invitation/shell slips, ruled fields, stamp badges, avatar rings, sealed empty-state backdrops. Stronger than `border-strong` by design. |
| `--color-print-shadow` | `#7A6A5B` (`neutral-500`) | `#29221C` (`neutral-900`) | Hard, unblurred offset print shadow (`--shadow-print-*`). On dark it is a lighter taupe "second ink pass", never black blur. Decorative, never a text/boundary contrast substitute. |
| `--color-drop` | `#EE9EAE` (`cordial-300`) | `#941634` (`cordial-700`) | The Cordial Drop mark: wordmark tittle, unread/new marker, registration-code prefix, seal glyph, folio lead, Splash. 8.86:1 dark canvas / 7.50:1 light canvas. |
| `--color-measure-idle` | `var(--color-border-strong)` (`#877664`) | `var(--color-border-strong)` (`#7A6A5B`) | Inactive ticks of `CordialMeasure`; ≥ 3.23:1 dark / ≥ 3.72:1 light. |
| `--color-measure-active` | `var(--color-presence-voice)` (`#F2C15C`) | `var(--color-presence-voice)` (`#85520A`) | Active speaking-meter ticks and Splash/typing Measure accent. |
| `--color-drop-muted` | `#941634` (`cordial-700`) | `#D6C8B3` (`neutral-200`) | Optional poster watermark at reduced emphasis; never used for functional unread indicators. |
| `--pattern-ledger-line` | `rgba(214, 200, 179, 0.06)` | `rgba(41, 32, 25, 0.06)` | Horizontal measure-grid hairline on auth poster, Splash and empty backdrops only. |
| `--pattern-margin-rule` | `rgba(238, 158, 174, 0.28)` | `rgba(148, 22, 52, 0.22)` | Single vertical Cordial margin rule on the poster backdrops. |
| `--pattern-ledger-step` | `32px` | `32px` | Vertical rhythm of the measure grid (`repeating-linear-gradient` step); not for component spacing. |
| `--pattern-margin-offset` | `24px` | `24px` | Inset of the vertical margin rule from the poster's text edge. |

**Pattern implementation:** use `background-image: repeating-linear-gradient(to bottom, transparent 0 31px, var(--pattern-ledger-line) 31px 32px)` for the horizontal rule grid, plus one absolutely positioned 1 px vertical rule at `left: var(--pattern-margin-offset)` in `--pattern-margin-rule`. Apply only to wrapper backdrops (poster panel, Splash, empty-state field), never to message lists, forms or dialogs, and set `background-image: none` inside `forced-colors: active` / `prefers-contrast: more`. No raster noise, no SVG grain filter, no tiled PNG.

**Drop-zone rule:** `--color-drop` is brand ink, never a status or error colour. `--color-border-ink` and `--color-print-shadow` are darker/lighter structural inks, not accents; all contrast pairs for them are listed below.

### 2.5 Contrast verification (measured, actual ratios)

**Dark theme — key pairs**

| Foreground | Background | Ratio | Requirement | Result |
|---|---|---|---|---|
| Text primary `#F4EEE3` | Canvas `#171411` | 15.89:1 | ≥ 4.5 | Pass |
| Text primary `#F4EEE3` | Surface-1 `#1D1915` | 15.13:1 | ≥ 4.5 | Pass |
| Text primary `#F4EEE3` | Surface-2 `#27211B` | 13.78:1 | ≥ 4.5 | Pass |
| Text primary `#F4EEE3` | Selected `#35181D` | 13.99:1 | ≥ 4.5 | Pass |
| Text secondary `#D6C8B3` | Surface-1 `#1D1915` | 10.62:1 | ≥ 4.5 | Pass |
| Text secondary `#D6C8B3` | Surface-2 `#27211B` | 9.68:1 | ≥ 4.5 | Pass |
| Text secondary `#D6C8B3` | Selected `#35181D` | 9.83:1 | ≥ 4.5 | Pass |
| Text muted `#A79782` | Surface-1 `#1D1915` | 6.15:1 | ≥ 4.5 | Pass |
| Text muted `#A79782` | Surface-2 `#27211B` | 5.60:1 | ≥ 4.5 | Pass |
| Text muted `#A79782` | Surface-3 `#322A22` | 4.96:1 | ≥ 4.5 | Pass |
| Text muted `#A79782` | Sunken `#11100D` | 6.70:1 | ≥ 4.5 | Pass |
| Text muted `#A79782` | Selected `#35181D` | 5.69:1 | ≥ 4.5 | Pass |
| Brand text `#F6C8CF` | Surface-1 `#1D1915` | 11.71:1 | ≥ 4.5 | Pass |
| Brand text `#F6C8CF` | Surface-2 `#27211B` | 10.67:1 | ≥ 4.5 | Pass |
| Brand text `#F6C8CF` | Brand subtle `#35181D` | 10.83:1 | ≥ 4.5 | Pass |
| Brand text `#F6C8CF` | Canvas `#171411` | 12.30:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Brand solid `#B02042` | 6.71:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Brand hover `#CD3D5B` | 4.76:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Brand active `#941634` | 8.67:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Danger solid `#A8321D` | 6.69:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Danger hover `#C04324` | 5.16:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Danger active `#8A2817` | 8.76:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Success solid `#1F8050` | 4.93:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Success hover `#196642` | 6.95:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Warning solid `#9A600A` | 5.18:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Info solid `#1D6D7A` | 5.96:1 | ≥ 4.5 | Pass |
| Success fg `#7FD3A0` | Success subtle `#0F2A1D` | 8.57:1 | ≥ 4.5 | Pass |
| Warning fg `#F2C15C` | Warning subtle `#30240E` | 9.07:1 | ≥ 4.5 | Pass |
| Danger fg `#F59E82` | Danger subtle `#3D1B12` | 7.40:1 | ≥ 4.5 | Pass |
| Danger fg `#F59E82` | Danger subtle hover `#4A2015` | 6.69:1 | ≥ 4.5 | Pass |
| Info fg `#7AC3CC` | Info subtle `#10282E` | 7.70:1 | ≥ 4.5 | Pass |
| Presence online `#7FD3A0` | Surface-1 `#1D1915` | 9.76:1 | ≥ 3.0 non-text | Pass |
| Presence offline `#A79782` | Surface-1 `#1D1915` | 6.15:1 | ≥ 3.0 non-text | Pass |
| Presence voice `#F2C15C` | Surface-1 `#1D1915` | 10.45:1 | ≥ 3.0 non-text | Pass |
| Presence call `#7AC3CC` | Surface-1 `#1D1915` | 8.74:1 | ≥ 3.0 non-text | Pass |
| Presence online/offline/voice/call | Surface-3 `#322A22` | 7.87 / 4.96 / 8.43 / 7.05 | ≥ 3.0 non-text | Pass |
| Border strong `#877664` | Surface-1 `#1D1915` | 4.00:1 | ≥ 3.0 UI boundary | Pass |
| Border strong `#877664` | Surface-2 `#27211B` | 3.64:1 | ≥ 3.0 UI boundary | Pass |
| Border strong `#877664` | Surface-3 `#322A22` | 3.23:1 | ≥ 3.0 UI boundary | Pass |
| Border strong `#877664` | Sunken `#11100D` | 4.35:1 | ≥ 3.0 UI boundary | Pass |
| Focus ring `#F4EEE3` | Canvas `#171411` | 15.89:1 | ≥ 3.0 non-text | Pass |
| Focus ring `#F4EEE3` | Surface-1 `#1D1915` | 15.13:1 | ≥ 3.0 non-text | Pass |
| Focus ring `#F4EEE3` | Surface-2 `#27211B` | 13.78:1 | ≥ 3.0 non-text | Pass |
| Focus ring `#F4EEE3` | Surface-3 `#322A22` | 12.21:1 | ≥ 3.0 non-text | Pass |
| Tooltip text `#1D1915` | Tooltip bg `#F4EEE3` | 15.13:1 | ≥ 4.5 | Pass |
| Stage text `#F4EEE3` | Stage `#11100D` | 16.48:1 | ≥ 4.5 | Pass |
| Stage secondary `#D6C8B3` | Stage `#11100D` | 11.57:1 | ≥ 4.5 | Pass |
| Stage muted `#C0B19B` | Stage `#11100D` | 9.06:1 | ≥ 4.5 | Pass |
| Border ink `#D6C8B3` | Canvas `#171411` | 11.16:1 | ≥ 3.0 non-text | Pass |
| Border ink `#D6C8B3` | Surface-1 `#1D1915` | 10.62:1 | ≥ 3.0 non-text | Pass |
| Border ink `#D6C8B3` | Surface-2 `#27211B` | 9.68:1 | ≥ 3.0 non-text | Pass |
| Border ink `#D6C8B3` | Surface-3 `#322A22` | 8.57:1 | ≥ 3.0 non-text | Pass |
| Border ink `#D6C8B3` | Sunken `#11100D` | 11.57:1 | ≥ 3.0 non-text | Pass |
| Print shadow `#7A6A5B` | Surface-1 `#1D1915` | 3.36:1 | Decorative offset must stay visible (≥ 3.0) | Pass |
| Print shadow `#7A6A5B` | Surface-2 `#27211B` | 3.06:1 | Decorative offset must stay visible (≥ 3.0) | Pass |
| Drop `#EE9EAE` | Canvas `#171411` | 8.86:1 | ≥ 3.0 non-text | Pass |
| Drop `#EE9EAE` | Surface-1 `#1D1915` | 8.43:1 | ≥ 3.0 non-text | Pass |
| Drop `#EE9EAE` | Surface-2 `#27211B` | 7.68:1 | ≥ 3.0 non-text | Pass |
| Measure active `#F2C15C` | Surface-2 `#27211B` | 9.52:1 | ≥ 3.0 non-text | Pass |

**Light theme — key pairs**

| Foreground | Background | Ratio | Requirement | Result |
|---|---|---|---|---|
| Text primary `#29221C` | Canvas `#F4EEE3` | 13.57:1 | ≥ 4.5 | Pass |
| Text primary `#29221C` | Surface-1 `#FFFDF8` | 15.42:1 | ≥ 4.5 | Pass |
| Text primary `#29221C` | Surface-2 `#EDE5D6` | 12.52:1 | ≥ 4.5 | Pass |
| Text primary `#29221C` | Selected `#FBE4E7` | 12.95:1 | ≥ 4.5 | Pass |
| Text secondary `#4E433A` | Surface-1 `#FFFDF8` | 9.44:1 | ≥ 4.5 | Pass |
| Text secondary `#4E433A` | Surface-2 `#EDE5D6` | 7.67:1 | ≥ 4.5 | Pass |
| Text secondary `#4E433A` | Selected `#FBE4E7` | 7.93:1 | ≥ 4.5 | Pass |
| Text muted `#63564A` | Canvas `#F4EEE3` | 6.14:1 | ≥ 4.5 | Pass |
| Text muted `#63564A` | Surface-1 `#FFFDF8` | 6.98:1 | ≥ 4.5 | Pass |
| Text muted `#63564A` | Surface-2 `#EDE5D6` | 5.67:1 | ≥ 4.5 | Pass |
| Text muted `#63564A` | Surface-3 `#E3D9C7` | 5.07:1 | ≥ 4.5 | Pass |
| Text muted `#63564A` | Sunken `#FBF7EF` | 6.64:1 | ≥ 4.5 | Pass |
| Text muted `#63564A` | Selected `#FBE4E7` | 5.86:1 | ≥ 4.5 | Pass |
| Brand text `#941634` | Surface-1 `#FFFDF8` | 8.52:1 | ≥ 4.5 | Pass |
| Brand text `#941634` | Canvas `#F4EEE3` | 7.50:1 | ≥ 4.5 | Pass |
| Brand text `#941634` | Surface-2 `#EDE5D6` | 6.92:1 | ≥ 4.5 | Pass |
| Brand text `#941634` | Surface-3 `#E3D9C7` | 6.20:1 | ≥ 4.5 | Pass |
| Brand text `#941634` | Selected/subtle `#FBE4E7` | 7.16:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Brand solid `#941634` | 8.67:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Brand hover `#7B122D` | 10.68:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Brand active `#631028` | 12.84:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Danger solid `#A8321D` | 6.69:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Danger hover `#8A2817` | 8.76:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Danger active `#6F2012` | 11.10:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Success solid `#196642` | 6.95:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Success hover `#1F8050` | 4.93:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Warning solid `#85520A` | 6.54:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Warning hover `#9A600A` | 5.18:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Info solid `#1A5965` | 7.89:1 | ≥ 4.5 | Pass |
| White `#FFFFFF` | Info hover `#154852` | 10.09:1 | ≥ 4.5 | Pass |
| Success fg `#196642` | Success subtle `#D9F1E0` | 5.83:1 | ≥ 4.5 | Pass |
| Warning fg `#85520A` | Warning subtle `#FCEDC8` | 5.64:1 | ≥ 4.5 | Pass |
| Danger fg `#8A2817` | Danger subtle `#FDE4DA` | 7.21:1 | ≥ 4.5 | Pass |
| Danger fg `#8A2817` | Danger subtle hover `#FBD5C7` | 6.44:1 | ≥ 4.5 | Pass |
| Info fg `#1A5965` | Info subtle `#D6EEF1` | 6.52:1 | ≥ 4.5 | Pass |
| Presence online `#196642` | Surface-1 `#FFFDF8` / Surface-3 `#E3D9C7` | 6.84 / 4.97 | ≥ 4.5 text, ≥ 3 non-text | Pass |
| Presence offline `#63564A` | Surface-1 / Surface-3 | 6.98 / 5.07 | ≥ 4.5 text, ≥ 3 non-text | Pass |
| Presence voice `#85520A` | Surface-1 / Surface-3 | 6.44 / 4.68 | ≥ 4.5 text, ≥ 3 non-text | Pass |
| Presence call `#1A5965` | Surface-1 / Surface-3 | 7.76 / 5.64 | ≥ 4.5 text, ≥ 3 non-text | Pass |
| Border strong `#7A6A5B` | Surface-1 `#FFFDF8` | 5.11:1 | ≥ 3.0 UI boundary | Pass |
| Border strong `#7A6A5B` | Surface-2 `#EDE5D6` | 4.15:1 | ≥ 3.0 UI boundary | Pass |
| Border strong `#7A6A5B` | Surface-3 `#E3D9C7` | 3.72:1 | ≥ 3.0 UI boundary | Pass |
| Border strong `#7A6A5B` | Sunken `#FBF7EF` | 4.86:1 | ≥ 3.0 UI boundary | Pass |
| Focus ring `#941634` | Canvas `#F4EEE3` | 7.50:1 | ≥ 3.0 non-text | Pass |
| Focus ring `#941634` | Surface-1 `#FFFDF8` | 8.52:1 | ≥ 3.0 non-text | Pass |
| Focus ring `#941634` | Surface-2 `#EDE5D6` | 6.92:1 | ≥ 3.0 non-text | Pass |
| Focus ring `#941634` | Surface-3 `#E3D9C7` | 6.20:1 | ≥ 3.0 non-text | Pass |
| Tooltip text `#FFFDF8` | Tooltip bg `#393029` | 12.68:1 | ≥ 4.5 | Pass |
| Border ink `#29221C` | Canvas `#F4EEE3` | 13.57:1 | ≥ 3.0 non-text | Pass |
| Border ink `#29221C` | Surface-1 `#FFFDF8` | 15.42:1 | ≥ 3.0 non-text | Pass |
| Border ink `#29221C` | Surface-2 `#EDE5D6` | 12.52:1 | ≥ 3.0 non-text | Pass |
| Border ink `#29221C` | Surface-3 `#E3D9C7` | 11.21:1 | ≥ 3.0 non-text | Pass |
| Border ink `#29221C` | Sunken `#FBF7EF` | 14.67:1 | ≥ 3.0 non-text | Pass |
| Print shadow `#29221C` | Surface-1 `#FFFDF8` | 15.42:1 | Decorative offset must stay visible (≥ 3.0) | Pass |
| Drop `#941634` | Canvas `#F4EEE3` | 7.50:1 | ≥ 3.0 non-text | Pass |
| Drop `#941634` | Surface-1 `#FFFDF8` | 8.52:1 | ≥ 3.0 non-text | Pass |
| Drop `#941634` | Surface-2 `#EDE5D6` | 6.92:1 | ≥ 3.0 non-text | Pass |
| Measure active `#85520A` | Surface-2 `#EDE5D6` | 5.23:1 | ≥ 3.0 non-text | Pass |

Decorative borders (`border-subtle`, `border-default`) are below 3:1 by design and never form the sole boundary of an interactive component. Disabled controls are exempt from WCAG contrast minimums, but Vimto still renders disabled labels at muted-text contrast (≥ 5.0:1 on the disabled surfaces) so they stay readable.

### 2.6 Light theme mapping notes

- Activate light mode by setting `data-theme="light"` on the root element (or a light-theme scope) so semantic tokens resolve to their light values. Do not fork component styles or invert primitives.
- `neutral-50` and `neutral-900` swap roles across themes (dark primary text vs. light primary text, plus surface values that stay in their own theme column). Always map through semantic tokens.
- The call/video stage stays dark in both themes (`--color-stage-bg: #11100D`) for media legibility; overlays/cards on the stage use stage tokens, not light-theme surface tokens.
- Scrims differ per theme (74% warm-black vs. 44% warm-umber) because a paper-light UI needs less dimming to separate a modal.
- Shadows are tuned per theme (see §7); dark elevation leans on surface-value steps and 1 px borders, light elevation adds a slightly stronger shadow.
- If automatic OS theme switching is enabled later, it must switch at the semantic boundary only and preserve every measured pair above. Phase 0 ships dark only.

### 2.7 Color independence

- **Presence:** color + icon/shape (dot / hollow ring / speaker glyph / handset glyph) + text label. Avatar badges use shape and glyph; compact contexts add an accessible label.
- **Unread/selected:** count/dot + bold weight + `aria-current` + left indicator; never background tint alone.
- **Errors:** vermilion text + icon + border/message + `aria-invalid`; never a lone colored border.
- **Role badges:** text ("Owner", "Admin", "Member") + icon where meaningful.
- **Voice/call controls:** icon swap (Mic ↔ MicOff, Video ↔ VideoOff) + `aria-pressed` + text status ("You are muted", "Camera off").
- **Reds:** Cordial primary actions are filled; destructive controls are tonal/outlined with destructive icons and explicit verbs; see §0.5.

---

## 3. Typography

### 3.1 Font families, licensing, and loading

| Token | Family | Source & license | Loading |
|---|---|---|---|
| `--font-ui` | `"Segoe UI Variable Text", "Segoe UI Variable", "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif` | OS-provided fonts. Segoe UI Variable on Windows 11 / Segoe UI on Windows 10; Roboto on Android; Arial/Helvetica fallbacks. No bundling or web request. | Always available; no FOUT. |
| `--font-display` | `"Fraunces", "Iowan Old Style", "Palatino Linotype", Georgia, serif` | **Fraunces** by Undercase Type (Phaedra Charles & Flavia Zimbardi) for The Fraunces Project Authors. **SIL Open Font License 1.1** (`OFL.txt` must ship alongside the font; commercial use and app bundling allowed; do not sell the font by itself; do not rename reserved font names). Source: `github.com/undercasetype/Fraunces` / `github.com/googlefonts/fraunces`. | Bundle `fraunces-latin-full-normal.woff2` from `@fontsource-variable/fraunces` v5.3.2: **121,016 bytes (≈ 118 KB)**, Latin subset, normal style only, axes `opsz` 9–144, `wght` 100–900, `SOFT` 0–100, `WONK` 0–1. Local file, no CDN/network request. Include `OFL.txt` in the app's third-party notices and font folder. |
| `--font-mono` | `"Azeret Mono", ui-monospace, "Cascadia Mono", "Cascadia Code", "Roboto Mono", Consolas, "Liberation Mono", monospace` | **Azeret Mono** (variable) by Displaay / Martin Vácha; **SIL Open Font License 1.1** (`OFL.txt` ships with the font). Source: `@fontsource-variable/azeret-mono` v5.3.1. | Bundle `azeret-mono-latin-wght-normal.woff2`: **26,164 bytes (≈ 25.6 KB)**, Latin subset, normal style, axis `wght` 100–900. Local only, no CDN/network request. Weight roles: 450–600. |

**Deliberate decisions (Cordial Press signature system)**

- **Three typographic jobs, no template display sans.** The UI is **not** set in Inter, Space Grotesk, Poppins or Montserrat. Segoe UI Variable (Windows) / Roboto (Android) carry every reading, label, field, button and message line; Fraunces carries the poster/wordmark/masthead/empty-state display roles; Azeret Mono carries overlines, indices, field numbers, timestamps, counts, invite codes and technical hints. Azeret Mono never sets paragraphs or message bodies.
- **Fraunces** is an old-style soft serif with optical-size and `WONK` axes; in Cordial Press it appears in the wordmark, auth poster lines, community/channel mastheads, the "You're in" heading, page-level empty-state headings and the large poster-style empty states — never in message text, form labels or buttons. [BRAND.md](./BRAND.md) defines the wordmark tittle and poster composition.
- **Azeret Mono** is the material/meta counterpoint: squarish, ink-trap character that reads as printed label stock next to Fraunces and native UI type. It is a single extra bundled font (25.6 KB Latin WOFF2), not a third family system.
- `font-display: swap` on both bundled fonts; Fraunces fallback is Georgia/Palatino serif, Azeret fallback is system monospace. Both are local files, so swap is nearly instantaneous and never blocks text.
- Weights in use: **400** regular, **450** mono meta, **500** medium, **600** semibold, **700** bold (Fraunces display uses 600–620). Do not synthesize italics; there is no italic role in v1.

**Implementation reference (future CSS token layer)**

- Fraunces `@font-face`: `font-family: "Fraunces"; src: url("./fonts/fraunces-latin-full-normal.woff2") format("woff2"); font-weight: 100 900; font-style: normal; font-display: swap;` (verify relative path in build).
- Azeret Mono `@font-face`: `font-family: "Azeret Mono"; src: url("./fonts/azeret-mono-latin-wght-normal.woff2") format("woff2"); font-weight: 100 900; font-style: normal; font-display: swap;` Both packages are pre-subset variable WOFF2; no further axes are needed for Azeret.
- Fraunces axes: **wordmark** `font-variation-settings: "opsz" 110, "wght" 620, "SOFT" 70, "WONK" 1; letter-spacing: -0.02em;`; **auth poster** `font-variation-settings: "opsz" 120, "wght" 600, "SOFT" 55, "WONK" 1; letter-spacing: -0.025em; line-height: 0.98;`; **headline/masthead/empty state** `font-variation-settings: "opsz" 72, "wght" 600, "SOFT" 55, "WONK" 1;`. Use `font-family: var(--font-display); font-weight: 600;` as fallback where variation settings are unsupported.
- UI stack: `font-family: var(--font-ui); font-optical-sizing: auto; -webkit-font-smoothing: antialiased; text-rendering: optimizeLegibility;`.
- Mono stack: `font-family: var(--font-mono); font-variant-numeric: tabular-nums;` for overline/index/time/code roles. UI timestamps also prefer `font-variant-numeric: tabular-nums` on Roboto/Segoe; where a fallback lacks tabular figures, switch that element to `var(--font-mono)`.
- **Wordmark tittle CSS contract:** wrap the dotless `ı` (U+0131) in an `inline-block; position: relative` span; absolutely position a `0.17em` square `CordialDrop` at `left: 50%; transform: translateX(-50%); top: 0.01em; color: var(--color-drop)` (optically nudge y within ±0.02em against the real font at 20/28/40 px). Wordmark text carries `aria-label="Vimto"`; the dotless glyph and tittle SVG are decorative.

### 3.2 Type scale

| Role token | Family | Size / line-height | Weight | Letter-spacing | Primary uses |
|---|---|---|---|---|---|
| `poster` | Fraunces | `clamp(40px, 5vw, 64px)` / 0.98 | 600 | `-0.025em` | Desktop auth poster tagline only: "Private communication, without the bloat." (stacked 3–4 lines). Never body copy. |
| `display-lg` | Fraunces | 32 / 38 px | 600 | `-0.02em` | Mobile auth poster line, Splash wordmark, large page-level empty-state title on tall desktop |
| `display-sm` | Fraunces | 28 / 34 px | 600 | `-0.015em` | Page-level empty-state title (default), Phase 1 "You're in" heading, invited-slip heading (`Welcome back` / `Create your account`) |
| `headline` | Fraunces | 22 / 28 px | 600 | `-0.015em` | Community masthead, channel title, Profile slip heading ("Profile") — mastheads only, never message text |
| `heading-xl` | UI | 24 / 30 px | 700 | `-0.01em` | Modal/page titles: Settings, Community settings, Friends, profile display name (UI sans, not Fraunces) |
| `heading-lg` | UI | 20 / 28 px | 600 | `-0.01em` | Dialog titles, call overlay caller name, channel title emphasis |
| `heading-md` | UI | 18 / 26 px | 600 | `0` | Section titles, card headings |
| `heading-sm` | UI | 16 / 24 px | 600 | `0` | Card titles, pane headers, channel names |
| `body-lg` | UI | 16 / 24 px | 400 | `0` | **Message text**, composer input, Android inputs (prevents zoom), readable prose |
| `body-md` | UI | 14 / 22 px | 400 | `0` | Default UI body, helper text, desktop inputs, list secondary lines |
| `body-sm` | UI | 14 / 20 px | 400 | `0` | Dense metadata, bios in cards, inline chips (same 14 px floor, tighter leading) |
| `label-md` | UI | 14 / 20 px | 600 | `0` | Button labels, field labels, active tabs, menu item emphasis |
| `label-sm` | UI | 12 / 16 px | 600 | `0.01em` | Badges, small buttons, tabular counts, avatar initials |
| `caption` | UI | 12 / 16 px | 400 | `0.01em` | Timestamps, helper text, counters, "(edited)" markers, keyboard hints |
| `overline` | **Azeret Mono** | 12 / 16 px | 600 | `0.12em`, uppercase | Index/folio labels: `INVITATION No. 01`, slip overlines, `TEXT CHANNELS · 01–03`, field indices, poster colophon, stamp badge text (short strings only) |
| `mono-md` | **Azeret Mono** | 14 / 20 px | 500 | `0.06em` | Invite codes, registration-code stamp values, count numerals, server/version line |
| `mono-sm` | **Azeret Mono** | 12 / 16 px | 450 | `0.04em` | Message-row margin timestamps, channel indices (`01`), field numbers, shortcut hints, durations, typing/status seconds, folio |

**New role typography FAQ:** `overline` and both mono roles use `--font-mono`; `mono-sm` is tabular by default. `caption` stays UI sans for ordinary helper text and `(edited)` markers; timestamps specifically prefer `mono-sm`. Button labels stay `label-md` UI sans — never mono, except optional inline meta hints inside a slip footer.

**Rules**

- Minimum text size: **14 px** for all UI text, messages, labels, list content; **12 px** for captions, timestamps, badges, and the overline role. No 10–11 px text.
- Line height: body 1.5 (16/24); dense metadata 1.43 (14/20); headings 1.20–1.28; display 1.19–1.21.
- Headings use weight and size rather than color; secondary/muted colors are reserved for genuinely secondary information. Do not set entire panels in muted text.
- Line length: message/prose containers cap at `72ch`; bios/settings text at `60ch`. Messages keep 16 px horizontal padding.
- Truncation: names, usernames, channel names, and previews truncate with ellipsis and expose the full string via accessible name/title or profile. Never truncate errors, destructive-action copy, or helper text needed to complete a task.
- On Android, inputs use `body-lg` (16 px) minimum; OS font scaling applies; layouts wrap, not clip, at 200% text scale.
- Long words/usernames/messages wrap with `overflow-wrap: anywhere`; invite codes wrap at group separators.
- Only the `overline` role is uppercase; avoid uppercase for sentences, buttons, field contents and messages. Mono indices before labels are `aria-hidden` whenever the adjacent text already names the control.
- **Role boundaries:** message body, composer, helper/error copy, form labels, buttons and navigation names use `--font-ui`; mastheads (community name, channel title, auth slip heading, "You're in", page empty-state heading) use Fraunces; `overline`, `mono-md`, `mono-sm` use Azeret Mono. Never set a paragraph in mono or a form label in Fraunces.
- Poster tagline line-break rhythm: desktop poster breaks `Private` / `communication,` / `without the` / `bloat.` (or 3 lines if column is narrow); mobile masthead uses `Private communication,` / `without the bloat.` at `display-sm`.

### 3.3 Wordmark, app icon, and brand expression — the Drop

The complete motif geometry (SVG paths), sizes, usage rules and do/don't sheet are in **`BRAND.md` §3**. This section is the implementation contract for the wordmark and icon artwork.

- **Wordmark:** render the text `Vımto` — dotless `ı` (U+0131) — in Fraunces 600 with `font-variation-settings: "opsz" 96, "wght" 620, "SOFT" 70, "WONK" 1`, `letter-spacing: -0.02em`, then place one `CordialDrop` SVG over the dotless `ı` as its tittle (`--color-drop`: `#EE9EAE` dark / `#941634` light; letters use `--color-text-primary`). The element carries `aria-label="Vimto"`; inner glyphs are `aria-hidden`. Sizes: `--wordmark-size` 24–28 px in the app masthead/header, 36–40 px on the Splash/auth poster. At ≥ 20 px the tittle is `0.17em`; never render it smaller than 20 px total. No tagline is locked inside the wordmark; the tagline "Private communication, without the bloat." is separate Fraunces poster/body-role copy.
- **Drop SVG path (the one mark):** `viewBox="0 0 24 24"`, single filled path `M12 1.75C12 1.75 5.2 8.85 5.2 14.2C5.2 18 8.25 21.1 12 21.1S18.8 18 18.8 14.2C18.8 8.85 12 1.75 12 1.75Z`. Filled only, no stroke/gloss/face/highlight; never substitute a Lucide droplet. Sizes `--motif-drop-xs` 6 px, `-sm` 8 px, `-md` 16 px, `-lg` 40 px, `-xl` 112 px, poster watermark `clamp(128px, 18vw, 240px)`.
- **Optional seal:** `CordialSeal` = 40 / 64 / 88 px circle (`--motif-seal-sm/md/lg`) with 1.5 px `border-ink` outer ring, 1 px inner rule inset 4 px (`border-subtle`), centred Drop at 36% of size, `CordialMeasure` (22 × 16) below it on md/lg only; fill `surface-2`, hard print shadow scaled by size (`--shadow-print-2` sm, `--shadow-print-4` md, `--shadow-print-5` lg), no blur/glow. Used on Splash (md) and empty states (md/lg). Full geometry in `BRAND.md` §3.4.

**App icon (flat Drop on paper — replaces the earlier monogram icon):**

- **Master artwork (1024 × 1024 px, SVG source):** full-bleed warm oat-paper field `#F4EEE3`; one centred Cordial `#941634` Drop (`CordialDrop` path, about 56% of canvas height, vertical optical centre ≈ 49%) with a 1.5% ink `#29221C` outline and a hard 3.5% down-right offset `#29221C` print shadow; optional tiny 5-tick Cordial Measure cut in the lower belly in the paper colour only at sizes ≥ 128 px. No rounded/card frame inside the artwork, no gradients, no glow, no text. The OS/launcher mask supplies the outer silhouette.
- **Windows `.ico` (16, 20, 24, 32, 40, 48, 64, 128, 256 px):** flat paper field `#F4EEE3` with the Cordial `#941634` Drop; at 16–24 px use the simplified variant — solid `#941634` Drop on paper, **no outline and no offset shadow** so the silhouette stays crisp; at 32 px+ add the `#29221C` hard offset. System title-bar icons use the 32 px source (`icon.ico` generated from the 1024 master with these size overrides).
- **Android adaptive icon:** background layer flat `#F4EEE3`; foreground layer the Cordial `#941634` Drop centred within the central 66% safe zone (≈ 68% of the 108 dp canvas) with `#29221C` 1.5 px outline and hard offset at full density; no text. Monochrome/themed icon layer: Drop silhouette only (system tints it).
- **In-app mark:** on dark ink surfaces use a small `CordialDrop` in `--color-drop` (Cordial-light `#EE9EAE`); the app icon itself stays the fixed paper/red artwork regardless of theme.
- **Clear space / minimum:** keep at least one Drop-width of clear space around the icon artwork; never place the standalone Drop glyph below 6 px. Do not use emoji, chat bubbles, sparkles, a letter "V" placeholder, or the old colored-V icon.

---

## 4. Spacing scale

Base unit: **4 px**. `--space-{step}` = `step × 4px`.

| Token | Value | Common use |
|---|---|---|
| `--space-0` | 0 | Reset |
| `--space-1` | 4 px | Icon-to-label tight gap, badge inset, presence cutout offset |
| `--space-2` | 8 px | Compact stacks, tooltip padding-y, chip gaps, message action gap |
| `--space-3` | 12 px | Button row gaps, list row inner gap, avatar-to-text gap, input padding-x |
| `--space-4` | 16 px | Default content padding, message horizontal padding, modal body padding |
| `--space-5` | 20 px | Roomier card padding, section gap |
| `--space-6` | 24 px | Desktop modal padding, mobile screen side padding |
| `--space-8` | 32 px | Between form groups, section gaps, empty-state icon-to-title gap |
| `--space-10` | 40 px | Major settings blocks, empty-state vertical offset |
| `--space-12` | 48 px | Auth rhythm, desktop modal gutters |
| `--space-16` | 64 px | Large section separation |
| `--space-20` | 80 px | Empty-state top spacing on tall desktop viewports |

**Layout spacing tokens**

| Token | Value | Use |
|---|---|---|
| `--space-page-mobile` | 24 px | Side padding on mobile auth, settings, empty states (plus safe areas) |
| `--space-pane-pad` | 16 px | Standard content pane padding |
| `--space-list-row-pad-x` | 12 px | Sidebar/rail list horizontal padding |
| `--space-list-row-pad-y` | 8 px | Sidebar/friends list vertical padding |
| `--space-message-gap` | 2 px within a group, 8 px before a new group | Message list rhythm; density comes from spacing, not tiny type |
| `--space-control-gap` | 8 px | Gap between adjacent buttons/icon buttons |
| `--space-section-gap` | 24 px | Gap between settings sections |

Do not introduce arbitrary spacing values; optical adjustments of 1–2 px belong in component tokens and must be documented.

---

## 5. Radii

Crisp printed slips, not soft cards. **Cordial Press shrinks radii one step** so stamps and ruled paper stay legible as printed matter: 2 px tags, 4 px stamps/slips, 6 px wells, 8 px dialogs, 10 px bottom sheets. Pill/round shapes are allowed only for avatars, presence dots, the circular seal and circular overlay controls — never for buttons, tabs, inputs or count badges.

| Token | Value | Uses |
|---|---|---|
| `--radius-none` | 0 | Full-bleed panes, rules, dividers, table cells, poster/pattern backdrops |
| `--radius-xs` | 2 px | Stamp/role/status/count badges, kbd hint chips, checkbox inner checks, tiny field ticks |
| `--radius-sm` | **4 px** | **Default stamp/leaf radius:** buttons, IconButton stamps, ruled fields' code/textarea boxes, invitation slip, Phase 1 shell leaves, channel rows |
| `--radius-md` | 6 px | Message composer slip, boxed inputs/fields, participant tiles, toasts, invite/code containers, dropdown-menu panels, popovers |
| `--radius-lg` | 8 px | Dialogs/modals, community rail items, profile dialog, small floating panels, command/confirm dialogs |
| `--radius-xl` | **10 px** | Bottom sheets (top corners only), call stage/card panels, large profile overlay on mobile |
| `--radius-full` | 9999 px | Avatars, presence dots, circular seal, circular icon controls inside voice/call overlays only |

Component mapping: stamp buttons/leaves/slips/tags (`radius-sm` 4); badge tags and count stamps (`radius-xs` 2); boxed inputs/composer/tiles/toasts (`radius-md` 6); rail plates (`radius-lg` 8); modals (`radius-lg` 8); bottom sheets/call cards (`radius-xl` 10); **never** pill buttons, pill tabs, pill inputs or pill count badges. The previous `--radius-2xl` is retired; auth slips use `--radius-sm` (4 px). App icon silhouettes are owned by OS masks (Windows Explorer rounds the `.ico`; Android uses adaptive masks).

---

## 6. Borders and strokes

| Token | Value | Use |
|---|---|---|
| `--border-width-0` | 0 | None |
| `--border-width-1` | 1 px | Hairline dividers, ledger/date rules, inner seal ring, footer colophon rule, quiet outlines |
| `--border-width-ink` | **1.5 px** | **Stamp/leaf ink outline:** buttons, IconButton stamps, invitation/shell slips, avatar rings, badge stamps, ruled field bottom rules and registration-code box, seal outer ring |
| `--border-width-2` | 2 px | Focus ring, active tab underline, measure-rule Cordial segment, speaking ring, self-view inset, selected channel edge marker (2 px, no left-border card) |
| `--border-width-3` | 3 px | Emphasized speaking ring on large call tiles only |
| `--border-width-4` | 4px × 28px | Rail active indicator bar drawn as a rounded pseudo-element, not a border |

- Solid rules only; no decorative dashed borders except an optional 1 px dashed focus-adjacent helper around the read-only invite code field (not used for status). No drop zones in v1.
- Dividers: 1 px `--color-border-subtle` inside ledger/list structures; section and slip outlines use 1.5 px `--color-border-ink`; quiet/quiet-field lines use `--color-border-strong` where an interactive boundary needs 3:1 and the stronger stamp outline would be visually excessive (e.g. compact checkbox).
- **Stamps** = `1.5px solid var(--color-border-ink)` + hard print shadow. **Secondary/quiet ghost actions** rest without outline; hover shows a ruled underline or tinted wash. **Tonal danger-outline** stamps use `background: var(--color-danger-bg-subtle)`, `color/icon: var(--color-danger-fg)`, a 1.5 px `var(--color-danger-fg)` outline (high visibility in both themes), and their hard print shadow; `--color-danger-border` remains for quiet danger containers. See §12.1.
- **Ruled fields:** standard auth/profile text inputs use `border: 0; border-bottom: var(--border-width-ink) solid var(--color-border-ink)` on a transparent/sunken field; on focus the outline stays the primary 2 px `--color-focus-ring` and the bottom rule becomes 2 px `--color-border-focus`. Registration code and textarea slips use the full 1.5 px ink outline box.
- Focus: 2 px `--color-focus-ring` outline with 2 px offset — always present on every control, including stamps whose shadow may overlap nearby edges; never replace focus with the print shadow.

---

## 7. Elevation, print shadows, and press mechanics

Cordial Press has **no blurred elevation shadows**. The physical model is a stack of printed sheets and stamped ink: flat surfaces sit directly on one another; stamps and leaves get a **hard, unblurred offset shadow** to the bottom-right, as if a second ink plate missed registration. The dark theme shadow is a lighter warm taupe (`#7A6A5B`, 3.36:1 on surface-1) rather than black — it reads on ink. The light theme shadow is solid ink (`#29221C`, 15.42:1 on surface-1). Both are the single semantic token `var(--color-print-shadow)`.

| Token | Value (both themes; colour is `--color-print-shadow`) | Use |
|---|---|---|
| `--shadow-print-0` | `none` | Flat rows, panes, disabled stamps, pressed state |
| `--shadow-print-1` | `1px 1px 0 var(--color-print-shadow)` | Tiny stamp badges, focus-adjacent micro marks (rare) |
| `--shadow-print-2` | `2px 2px 0 var(--color-print-shadow)` | Compact stamps/sm buttons, tooltip, small chips, seal-sm |
| `--shadow-print-3` | `3px 3px 0 var(--color-print-shadow)` | **Default stamp rest:** buttons (md/lg), IconButton stamps, shell leaves at small sizes, profile avatar ring |
| `--shadow-print-4` | `4px 4px 0 var(--color-print-shadow)` | **Stamp hover** (with `translate(-1px,-1px)`), dropdown menus, toasts, mobile mini-bar, seal-md |
| `--shadow-print-5` | `5px 5px 0 var(--color-print-shadow)` | Invitation slip, profile/shell leaves (desktop), modals/dialogs, bottom sheets, seal-lg |
| `--shadow-print-6` | `7px 7px 0 var(--color-print-shadow)` | Large poster leaf overlap / call card only (never every card) |
| `--press-lift` | `translate(-1px, -1px)` | Hover transform of interactive stamps (paired with `--shadow-print-4`) |
| `--press-down` | `translate(2px, 2px)` | Active transform of stamps (paired with `--shadow-print-0`) |
| `--shadow-focus` | `0 0 0 2px var(--color-bg-canvas), 0 0 0 4px var(--color-focus-ring)` | Alternate focus ring where outline clipping is possible (ring, not elevation) |

**Press state table (interactive stamps):**

| State | Background | Outline | Shadow | Transform | Duration |
|---|---|---|---|---|---|
| Rest | variant fill | 1.5 px `border-ink` (danger: `danger-fg`) | `--shadow-print-3` (compact buttons `-2`) | none | — |
| Hover (hover-capable pointer) | variant hover fill | same | `--shadow-print-4` | `--press-lift` | 90 ms `--easing-standard` |
| Active / pressed | variant active fill | same | `--shadow-print-0` | `--press-down` | 90 ms `--easing-standard` |
| Focus-visible | unchanged | 2 px `--color-focus-ring` outline, 2 px offset | unchanged | unchanged | instant |
| Disabled | `surface-3` (or reduced-contrast variant) | transparent / `border-subtle` | `--shadow-print-0` | none | — |
| Loading | variant fill at busy state + inline spinner | same as rest | `--shadow-print-2` (settled) | none | — |

- **Rules:** hover lift only on fine pointers (`@media (hover: hover) and (pointer: fine)`), never sticky-hover on touch. Transform never moves the element's layout box; reserve 6 px gutters around stamped controls inside overflow containers so the offset shadow and focus ring are not clipped. Do not put print shadows on message rows, body text, icons, or every heading; shadows belong to stamps, leaves, floating panels, avatars (header/profile only) and the seal.
- **Reduced motion / forced colors:** under `prefers-reduced-motion: reduce`, disable `--press-lift`/`--press-down` transforms and shadow size changes; :hover uses hover fill only, and :active uses the active fill (plus optional 1 px inset ring). Under `forced-colors: active`, hard shadows are removed (`box-shadow: none`) and the 1.5 px `border-ink` remains as the boundary; focus outlines use system `Highlight`.
- **Material ceiling:** one shadow per element, maximum `--shadow-print-5` on leaves/modals and `-6` only on the overlapping auth poster/slip leaf and call stage. No glassmorphism: sheets/dialogs/menus are opaque; only scrims are translucent. No inset highlights, neon, or colored/blurred shadows. Legacy blurred `--shadow-0…4` tokens are retired.

---

## 8. Z-index layers

Global stacking tokens only. Components that create a stacking context manage internal z-index locally. Menus, toasts, and tooltips are portaled to the root.

| Token | Value | Layer / examples |
|---|---|---|
| `--z-base` | 0 | Normal flow, message list |
| `--z-raised` | 10 | Raised cards, composer top fade, floating new-messages button |
| `--z-sticky` | 20 | Sticky content headers inside panes, sticky settings section headers |
| `--z-shell` | 100 | Community rail, sidebar, member list, bottom tab bar |
| `--z-banner` | 200 | ConnectionBanner |
| `--z-voice-bar` | 300 | Desktop VoiceControlBar; mobile mini-bar |
| `--z-scrim` | 400 | Shared scrim for modals, sheets, drawers |
| `--z-sheet` | 410 | Bottom sheets, mobile drawers, community switcher |
| `--z-modal` | 420 | Desktop modals/dialogs (Join community, Settings, Community settings, Profile, Confirm) |
| `--z-call-overlay` | 500 | CallOverlay (incoming/outgoing/active call) |
| `--z-menu` | 600 | DropdownMenu, popovers, context menus |
| `--z-toast` | 700 | Toasts (visible above call overlay) |
| `--z-tooltip` | 800 | Tooltips |
| `--z-debug` | 900 | Development HUD only; never shipped |

---

## 9. Layout tokens

| Token | Value | Notes |
|---|---|---|
| `--bp-compact-min` | 768 px | Compact desktop starts; mobile single-pane below |
| `--bp-desktop-min` | 1024 px | Full desktop three-pane layout starts |
| `--bp-wide-min` | 1280 px | Member list default-open threshold |
| `--bp-phone-landscape-guard` | `(pointer: coarse) and (max-height: 480px)` | Forces mobile single-pane layout in phone landscape |
| `--layout-rail-w` | 72 px | Desktop community rail |
| `--layout-rail-w-compact` | 64 px | Compact community rail |
| `--layout-sidebar-w` | 240 px | Channel / Friends sidebar |
| `--layout-member-list-w` | 240 px | Optional desktop member list |
| `--layout-member-drawer-w` | 280 px | Compact overlay member drawer |
| `--layout-header-h` | 56 px | Content header, mobile app bar |
| `--layout-user-panel-h` | 64 px | Sidebar user panel |
| `--layout-voice-bar-h` | 64 px | Desktop voice control bar |
| `--layout-voice-mini-h` | 56 px | Mobile voice mini-bar |
| `--layout-tabbar-h` | 56 px | Mobile bottom tab bar (+ bottom safe-area inset) |
| `--layout-composer-min-h` | 56 px | Message composer resting height |
| `--layout-composer-max-h` | 160 px | Composer growth cap before internal scroll |
| `--layout-content-min-w` | 360 px | Minimum content width before sidebar collapses |
| `--layout-auth-poster-max-w` | 1180 px | Max width of the desktop auth paste-up (poster + invitation slip) |
| `--layout-auth-slip-w` | 432 px | Invitation slip width on desktop (min 400 / max 432); on Android it is `100% − 32px` |
| `--layout-auth-slip-overlap` | 24 px | How far the slip overlaps the poster leaf's right edge at ≥ 1024 px |
| `--layout-auth-poster-min-h` | 620 px | Minimum poster height on desktop auth |
| `--layout-shell-max-w` | 980 px | Max content width of the authenticated masthead/main/colophon column |
| `--layout-masthead-min-h` | 72px | Authenticated shell header (wordmark + user stamp block); mobile override 64px in the media query |
| `--layout-shell-spread-gap` | 32px | Gutter between the two leaves of the Phase 1 shell; mobile override 20px |
| `--layout-settings-w` | 720 px | Settings dialog width (desktop) |
| `--layout-settings-h` | 560 px | Settings dialog height (desktop) |
| `--layout-community-settings-w` | 760 px | Community settings dialog width |
| `--layout-community-settings-h` | 580 px | Community settings dialog height |
| `--layout-modal-gutter` | 48 px | Minimum desktop modal margin |
| `--layout-touch-min` | 44 px | Minimum Android touch target |
| `--layout-control-sm` | 32 px | Small desktop control height |
| `--layout-control-md` | 40 px | Default desktop control height |
| `--layout-control-lg` | 48 px | Primary CTA on mobile; large desktop CTA |
| `--layout-icon-btn-desktop` | 36 px | Desktop IconButton hit target (32 px compact variant allowed) |
| `--layout-safe-top` | `env(safe-area-inset-top, 0px)` | Runtime safe-area alias |
| `--layout-safe-right` | `env(safe-area-inset-right, 0px)` | Runtime safe-area alias |
| `--layout-safe-bottom` | `env(safe-area-inset-bottom, 0px)` | Runtime safe-area alias |
| `--layout-safe-left` | `env(safe-area-inset-left, 0px)` | Runtime safe-area alias |

Message content caps at `960px` inside the content pane on ultra-wide screens, centered with 16–24 px padding. Voice tile grid caps at `1120px`. Breakpoint values are constants reused in `@media` conditions (CSS custom properties cannot be used inside media queries).

---

## 10. Iconography & brand marks

- **One outline icon set: Lucide** (ISC license). Do not mix with filled packs, icon fonts, or emoji. Presence dots/speaking rings are CSS shapes.
- **Sizes:** 16 px inline with `caption`/`label-sm`; 20 px default inside buttons, menus, inputs, and list leading icons; 24 px for primary navigation (rail, bottom tabs), mobile app bars, call controls, and identity marks. Page empty states use `CordialSeal` (§10.1) instead of icon discs; inline section-empty states use a Lucide icon + UI copy, never a large icon-in-circle illustration.
- **Stroke:** 1.75 px at 20–24 px, 1.5 px at 16 px (optical adjustment); round caps/joins; inherit `currentColor`. Icons are not decorative gradients or multi-color glyphs.
- **Status icons** are always paired with text/accessible labels (MicOff + "Muted"/"You are muted", WifiOff + offline copy, TriangleAlert + error text, Check + "Copied"). Decorative icons are `aria-hidden="true"` and `focusable="false"`.
- **Icon-only buttons** always have an accessible name; desktop gets a hover/focus tooltip; Android relies on the accessible name plus labels where space allows.
- **Action-to-icon map (Lucide names):**

| Action | Icon | Action | Icon |
|---|---|---|---|
| Friends / people | `Users` | Settings | `Settings` |
| Add / join | `Plus` | Close | `X` |
| Send message | `SendHorizontal` | More actions | `MoreHorizontal` |
| Text channel | `Hash` | Voice channel | `Volume2` |
| Join voice / connected voice | `Volume2` / `AudioLines` | Mute | `Mic` / `MicOff` |
| Deafen | `Headphones` / `HeadphoneOff` | Disconnect voice | `PhoneOff` |
| Voice call | `Phone` | Video / camera | `Video` / `VideoOff` |
| End call / Decline | `PhoneOff` | Member list | `PanelRight` |
| Back | `ArrowLeft` | Copy / copied | `Copy` / `Check` |
| Search / filter | `Search` | Lock / private | `Lock` |
| Offline | `WifiOff` | Warning / error | `TriangleAlert` |
| Owner role | `Crown` or `ShieldCheck` | Admin role | `Shield` |
| Deleted tombstone | `Trash2` (muted) | Add friend | `UserPlus` |
| Pending | `Clock` | Block | `Ban` |
| Rotate invite code | `RotateCw` | Sign out | `LogOut` |

- **App icon and wordmark:** see §3.3 and `BRAND.md` §3. Never use unicode symbols or emoji as UI icons.

### 10.1 Signature motif tokens — Drop, Measure, Seal

All geometry is inline SVG ≤ 2 KB or plain CSS; no raster, no filters, no shared icon-font glyphs. Source paths live in `BRAND.md` §3.

| Token | Value | Use |
|---|---|---|
| `--motif-drop-xs` | 6px | Wordmark tittle at wordmark sizes ≥ 20px; smallest code/inline mark |
| `--motif-drop-sm` | 8px | Unread/new Drop marker on channel rows, rail community plate, folio lead |
| `--motif-drop-md` | 16px | Registration-code field prefix, slip corner stamp, list accent |
| `--motif-drop-lg` | 40px | Compact seal center, small empty state |
| `--motif-drop-xl` | 112px | Seal center on large empty state, mobile poster watermark |
| `--motif-drop-watermark` | `clamp(128px, 18vw, 240px)` | Desktop auth poster watermark (decorative, aria-hidden) |
| `--motif-drop-viewbox` | `0 0 24 24` | SVG viewBox; path in BRAND.md §3.1 |
| `--motif-drop-tittle-size` | `0.17em` | Tittle overlay on the dotless ı (wordmark CSS contract §3.1) |
| `--motif-measure-tick-w` | 2px | CordialMeasure tick width |
| `--motif-measure-gap` | 3px | Gap between Measure ticks |
| `--motif-measure-h1` | 6px | Outer ticks (ticks 1 and 5) |
| `--motif-measure-h2` | 10px | Inner ticks (ticks 2 and 4) |
| `--motif-measure-h3` | 14px | Centre tick (tick 3) |
| `--motif-measure-h4` | `var(--motif-measure-h2)` | Mirror alias for tick 4 (optional CSS list) |
| `--motif-measure-h5` | `var(--motif-measure-h1)` | Mirror alias for tick 5 (optional CSS list) |
| `--motif-measure-w` | 22px | `5×2 + 4×3` total width |
| `--motif-measure-h` | 16px | viewBox height, bottom-aligned ticks |
| `--motif-typing-drop` | 4px | Three ambient typing Drops |
| `--motif-seal-sm` | 40px | Seal, drop only (no Measure, no radial ticks) |
| `--motif-seal-md` | 64px | Splash seal; Drop + Measure |
| `--motif-seal-lg` | 88px | Empty-state seal; Drop + Measure + optional 8 radial ticks |
| `--motif-seal-ring-w` | 1.5px | Outer seal ring, uses `--color-border-ink` |
| `--motif-seal-inset` | 4px | Inner 1px rule inset, uses `--color-border-subtle` |
| `--motif-seal-drop-ratio` | 36% | Drop width as share of seal diameter |
| `--motif-rule-segment-w` | 16px | Cordial bar at the start of a measure rule; 2px high (`--border-width-2`) |
| `--motif-rule-height` | 1.5px | Measure-rule ink line, uses `--color-border-ink` |
| `--wordmark-size` | 28px | Default masthead/header wordmark; poster/splash override 36–40px via component scope |
| `--wordmark-weight` | 620 | Fraunces `wght` axis for wordmark |
| `--wordmark-tracking` | `-0.02em` | Wordmark letter-spacing |

**Placement contract (summary; full map in `BRAND.md`):**

| Location | Drop | Measure | Seal / folio | Index (Azeret Mono) |
|---|---|---|---|---|
| Splash / restore | Seal center + wordmark tittle | Tick loader replaces spinner | Seal md; folio footer | Status line `RESTORING YOUR SESSION` |
| Auth poster | Wordmark tittle + giant watermark | Poster footer end mark | Watermark + folio/colophon | Poster top/bottom overline |
| Invitation slip | Tittle + slip overline lead + Registration-code field prefix | Footer micro mark (optional) | Corner overline `INVITATION No. 01` | `01`, `02`, `03`, `04` field indices |
| Auth primary action | — | — | — | — (button label UI sans) |
| Auth switch link | — (keep a plain underlined switch link, no Drop decoration) | — | — | — |
| Shell masthead | Wordmark tittle | — | — | `@username`, server line, folio |
| `You're in` leaf | Watermark/seal top-right | — | Seal md (empty/poster style) | `01/02/03` row indices |
| Profile slip | — | — | — | `PROFILE · 01` overline; counter `n / 280`; field indices optional |
| Chat rail/sidebar | Unread Drop marker (`8px`) on plates/rows | — | — | Community plate `01`, channel row index `01`, member counts |
| Messages | New/unread Drop divider lead | Typing (3 Drops) | — | Margin timestamp `10:02`, edited marker, date divider `21 DEC 2026` |
| Voice / calls | — | Speaking meter 5 ticks (honey) | — | `ON AIR`, participant counts, call timer |
| Empty states | Seal center Drop, optional folio lead | Seal Measure on md/lg | Seal md/lg + folio | Folio `PLATE 01` above Fraunces heading |
| App icon / wordmark | Artwork per §3.3, fixed paper/red | Optional ≥128 px | — | — |

**Motif do/don't:** no Drop as presence dot, bullet in paragraphs, cursor, or error icon; no second Drop shape; no Seal as button; no Measure as rating/progress bar; no Drop inside the text flow of a message; no random rotations; all decorative instances `aria-hidden="true"`. Unread markers always keep accessible "unread" text/count; `ON AIR` always accompanies "Voice connected"; seal/folio is decorative and never replaces the semantic heading.

---

## 11. Motion

Motion clarifies spatial change and acknowledges action. It is small, quick, and never required to understand state.

| Token | Value | Use |
|---|---|---|
| `--duration-instant` | `0 ms` | Reduced-motion substitute, immediate state swaps |
| `--duration-press` | **90 ms** | Stamp press: `transform` + shadow step, hover lift, `:active` color |
| `--easing-press` | `cubic-bezier(0.2, 0, 0, 1)` | Stamp press/lift; no spring, no bounce |
| `--duration-fast` | `90 ms` | Hover/pressed color transitions, tooltip fade, toggle thumb |
| `--duration-normal` | `140 ms` | Button/menu fade, tab indicator, toast enter/exit, small popover |
| `--duration-moderate` | `180 ms` | Modal fade/scale (0.98→1), bottom sheet slide, mini-bar slide-up, message enter |
| `--duration-slow` | `240 ms` | Full-screen call overlay fade, large drawer slide |
| `--easing-standard` | `cubic-bezier(0.2, 0, 0, 1)` | General enter/exit movement |
| `--easing-decelerate` | `cubic-bezier(0, 0, 0.2, 1)` | Elements entering (sheets, modals, mini-bar) |
| `--easing-accelerate` | `cubic-bezier(0.4, 0, 1, 1)` | Elements exiting |
| `--motion-ring-pulse` | `2000 ms ease-in-out infinite` | Speaking ring / incoming-call avatar breathing; disabled under reduced motion |
| `--motion-measure` | `1100 ms linear infinite` (5 ticks, 140 ms stagger) | Splash Measure loader and voice speaking Measure fill; static under reduced motion |
| `--motion-typing-drop` | `800 ms ease-in-out infinite` (3 Drops, 140 ms stagger, opacity 0.35→1) | Typing indicator Drops; static 45% opacity under reduced motion |
| `--motion-splash-settle` | `360 ms cubic-bezier(0.2, 0, 0, 1)` | One-time Splash seal/Drop settle (opacity + 4 px Y); skipped under reduced motion |
| `--motion-scrim` | `140 ms linear` | Scrim fade paired with sheets/dialogs |

**Rules**

- **Stamp press:** `transform` and shadow steps use `--duration-press` / `--easing-press`; hover lift only under `(hover: hover) and (pointer: fine)`. Never animate layout properties (`width`, `height`, `top`, `left`) for hover/press. Sheets/drawers animate `transform` + scrim `opacity` only.
- **Message enter:** 140 ms opacity + 4 px translateY, only for newly received messages while pinned to the bottom; never animate history loads or every row on screen entry. Message hover stamp controls appear/appear-off with 90 ms fade + 1 px translate; no spring.
- **Loops:** only `--motion-typing-drop` and `--motion-measure` may loop, and only while their status is active (typing present, Splash loading, voice speaking). `--motion-ring-pulse` is reserved for speaking/incoming calls. All pulses stay slow (≤ 0.9 Hz) and subtle; no bounce, elastic, parallax, confetti or scroll-triggered reveals on sections. Splash Drop uses one `--motion-splash-settle` at most.
- **Reduced motion:** under `prefers-reduced-motion: reduce`, set non-essential transition/animation durations to `0.01ms`, disable transforms (no press lift/down, slide, scale, popover scale, ring pulse, splash settle, skeleton shimmer), turn Measure/typing into static state markers, and use instant state changes or a plain opacity fade ≤ 100 ms. Stamp states still change fill/outline on hover/active. Progress spinners may remain simple rotating indicators or become static progress text. Toast auto-dismiss timing is unchanged.
- Toasts enter with a 140 ms fade + 4 px slide; reduced motion uses opacity only. Haptics remain optional Android enhancements.

---

## 12. Component-tier tokens

Dark values shown; light overrides only where the resolved semantic differs. Component tokens reference semantic/primitive tokens; values in parentheses are the resolved hex for verification.

### 12.1 Button

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--button-height-sm` | 32 px | — | Dense desktop controls |
| `--button-height-md` | 40 px | — | Default desktop button |
| `--button-height-lg` | 48 px | — | Mobile full-width CTAs, call actions, auth submit |
| `--button-radius` | `var(--radius-sm)` (4 px) | — | Stamp, never pill |
| `--button-border-width` | `var(--border-width-ink)` (1.5 px) | — | All stamps; ghost has `0` at rest |
| `--button-border` | `var(--color-border-ink)` (`#D6C8B3`) | — | 1.5 px ink outline on primary/secondary stamps |
| `--button-shadow` | `var(--shadow-print-3)` (3px 3px 0) | — | Rest stamp; compact `sm` uses `--shadow-print-2` |
| `--button-shadow-hover` | `var(--shadow-print-4)` (4px 4px 0) | — | With `--press-lift` on fine pointers |
| `--button-shadow-active` | `var(--shadow-print-0)` | — | With `--press-down` |
| `--button-press-lift` | `var(--press-lift)` | — | Hover transform |
| `--button-press-down` | `var(--press-down)` | — | Active transform |
| `--button-transition` | `var(--duration-press) var(--easing-press)` | — | transform, background-color, border-color, box-shadow (90 ms) |
| `--button-pad-x-sm` | 12 px | — | 32 px height |
| `--button-pad-x-md` | 16 px | — | 40 px height |
| `--button-pad-x-lg` | 20 px | — | 48 px height |
| `--button-gap` | 8 px | — | Icon-to-label gap |
| `--button-font-md` | `label-md` (14/20, 600) | — | — |
| `--button-font-lg` | `body-lg` at 600 (16/24, 600) | — | Mobile CTAs |
| `--button-primary-bg` | `var(--color-brand-solid)` (`#B02042`) | — | — |
| `--button-primary-bg-hover` | `var(--color-brand-solid-hover)` (`#CD3D5B`) | — | White text ≥ 4.76:1 in all states |
| `--button-primary-bg-active` | `var(--color-brand-solid-active)` (`#941634`) | — | — |
| `--button-primary-fg` | `var(--color-brand-on-solid)` (`#FFFFFF`) | — | — |
| `--button-secondary-bg` | `var(--color-bg-surface-2)` (`#27211B`) | — | — |
| `--button-secondary-bg-hover` | `var(--color-bg-surface-3)` (`#322A22`) | — | — |
| `--button-secondary-bg-active` | `var(--color-bg-surface-3)` | — | — |
| `--button-secondary-fg` | `var(--color-text-primary)` | — | — |
| `--button-secondary-border` | `var(--color-border-ink)` | — | 1.5 px ink outline for secondary stamps |
| `--button-ghost-bg` | `transparent` | — | — |
| `--button-ghost-bg-hover` | `var(--color-bg-hover)` | — | — |
| `--button-ghost-bg-active` | `var(--color-bg-pressed)` | — | — |
| `--button-ghost-fg` | `var(--color-text-primary)` | — | — |
| `--button-danger-bg` | `var(--color-danger-solid)` (`#A8321D`) | — | **Only final destructive commitment / active End call**; white text 6.69:1+ |
| `--button-danger-bg-hover` | `var(--color-danger-solid-hover)` | — | — |
| `--button-danger-bg-active` | `var(--color-danger-solid-active)` | — | — |
| `--button-danger-fg` | `var(--color-text-on-status)` (`#FFFFFF`) | — | — |
| `--button-danger-outline-bg` | `var(--color-danger-bg-subtle)` (`#3D1B12`) | — | **Default destructive entry point (tonal):** Decline, Kick entry, Delete community entry, Rotate code, destructive call control |
| `--button-danger-outline-bg-hover` | `var(--color-danger-bg-subtle-hover)` (`#4A2015`) | — | — |
| `--button-danger-outline-fg` | `var(--color-danger-fg)` (`#F59E82`) | — | Always paired with Trash2 / PhoneOff / UserMinus / RotateCw icon |
| `--button-danger-outline-border` | `var(--color-danger-fg)` (`#F59E82`) | — | **1.5 px tonal stamp outline** (high visibility in both themes); keeps icon/label contrast |
| `--button-danger-shadow` | `var(--shadow-print-3)` | — | Vermilion stamp gets the same hard print shadow (never red blur) |
| `--button-disabled-bg` | `var(--color-bg-surface-3)` | — | — |
| `--button-disabled-fg` | `var(--color-text-disabled)` | — | — |
| `--button-disabled-border` | `var(--color-border-subtle)` | — | Faint boundary only; no outline/shadow |
| `--button-disabled-shadow` | `var(--shadow-print-0)` | — | None |
| `--button-ghost-border` | `0` | — | Quiet toolbar/link action: no outline/shadow at rest; hover uses underline/wash; focus ring always |

### 12.2 TextField / Textarea / Composer

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--field-bg` | `transparent` (`var(--color-bg-surface-1)` shows through) | — | Rule-line input rests directly on the slip/leaf surface; `--field-bg-boxed` is for full-outline boxes |
| `--field-bg-hover` | `transparent` | — | Rule thickens / darkens on hover (no filled tile) |
| `--field-bg-focus` | `transparent` | — | Focus adds 2 px outline + 2 px Cordial/paper rule |
| `--field-bg-disabled` | `var(--color-bg-surface-3)` | — | — |
| `--field-bg-boxed` | `var(--color-bg-sunken)` (`#11100D`) | — | Textarea slips and boxed fields |
| `--field-border` | `var(--color-border-ink)` (`#D6C8B3`) | — | 1.5 px bottom rule for ruled fields; full 1.5 px outline for boxed fields |
| `--field-border-hover` | `var(--color-border-ink)` | — | Hover: rule width 2 px (no colour-only change) |
| `--field-border-focus` | `var(--color-border-focus)` | — | 2 px rule + 2 px outline with 2 px offset; never remove outline |
| `--field-border-error` | `var(--color-danger-fg)` | — | Rule becomes 2 px danger-fg + error icon + text (not color alone) |
| `--field-rule-width` | `var(--border-width-ink)` (1.5 px) | — | Resting ruled-field bottom rule |
| `--field-rule-width-focus` | `2px` | — | Focused/error rule |
| `--field-rule-gap` | 8 px | — | Space between visible label row and rule/input text |
| `--field-code-bg` | `var(--color-bg-sunken)` | — | Registration-code **stamp box** (full 1.5 px ink outline + 2px 2px hard print shadow) |
| `--field-code-border` | `var(--color-border-ink)` | — | 1.5 px full box outline |
| `--field-code-shadow` | `var(--shadow-print-2)` | — | Stamp-box offset (registration code only) |
| `--field-code-radius` | `var(--radius-sm)` (4 px) | — | — |
| `--field-code-prefix` | `var(--color-drop)` (`#EE9EAE` / `#941634`) | — | 16 px CordialDrop inside the registration-code box/prefix row |
| `--field-label-row-index` | `overline` Azeret Mono 12/16, muted/secondary | — | `01`, `02`, `03` before field label; `aria-hidden` |
| `--field-fg` | `var(--color-text-primary)` | — | — |
| `--field-placeholder` | `var(--color-text-muted)` | — | ≥ 4.96:1 |
| `--field-helper-fg` | `var(--color-text-muted)` | — | — |
| `--field-error-fg` | `var(--color-danger-fg)` | — | — |
| `--field-radius` | `var(--radius-sm)` (4 px) | — | For boxed fields and textarea/code boxes; ruled fields have 0 radius on the rule |
| `--field-height-md` | 40 px | — | Desktop single-line (ruled fields min-height 44 px including label row is set by component padding) |
| `--field-height-touch` | 48 px | — | Android single-line |
| `--field-pad-x` | 12 px | — | 16 px on touch large if needed |
| `--field-pad-y` | 10 px | — | Textarea vertical padding |
| `--field-font` | `body-md` desktop (14/22); `body-lg` Android (16/24) | — | Composer uses `body-lg` on all platforms |
| `--composer-bg` | `var(--color-bg-surface-2)` | — | **Index-card slip** on content surface-1 (not a rounded chat bubble) |
| `--composer-border` | `var(--color-border-ink)` | — | 1.5 px full outline |
| `--composer-radius` | `var(--radius-md)` (6 px) | — | Slip radius; 0 on mobile when edge-docked (optional sheet-like dock with top rule only) |
| `--composer-shadow` | `var(--shadow-print-3)` | — | Hard print offset; desktop only (mobile edge-docked slip has no shadow) |
| `--composer-pad` | 12 px 12 px 10 px | — | Outer padding around top line + field + send stamp |
| `--composer-field-bg` | `transparent` | — | Input text sits directly on the slip |
| `--composer-topline-fg` | `var(--color-text-muted)` | — | Azeret Mono overline `TO: #general` + point/character counter |
| `--composer-send-size` | 40 px desktop / 44 px touch | — | Rectangular Send stamp (`radius-sm` 4 px, 1.5 px ink outline, `--shadow-print-2` when active; icon + "Send" on desktop, icon + label or 44 px stamp on touch) |

### 12.3 IconButton, Avatar, Badge, Presence

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--icon-btn-size-md` | 36 px desktop / 44 px touch | — | Hit target; icon 20 px |
| `--icon-btn-size-sm` | 32 px desktop | — | Minimum desktop hit target |
| `--icon-btn-radius` | `var(--radius-sm)` (4 px) | — | Stamp square; round variant uses `var(--radius-full)` only inside voice/call overlays |
| `--icon-btn-stamp-border` | `var(--border-width-ink) solid var(--color-border-ink)` | — | `variant="stamp"` (visible toolbar/close buttons); ghost has none at rest |
| `--icon-btn-stamp-shadow` | `var(--shadow-print-2)` | — | Hover `--shadow-print-3` + `--press-lift`; active `--shadow-print-0` + `--press-down`; 90 ms press |
| `--icon-btn-fg` | `var(--color-text-secondary)` | — | Hover → `--color-text-primary` |
| `--icon-btn-fg-active` | `var(--color-text-primary)` | — | — |
| `--icon-btn-bg-hover` | `var(--color-bg-hover)` | — | On surface-2 use `--color-bg-surface-3` variant |
| `--icon-btn-danger-fg` | `var(--color-danger-fg)` | — | — |
| `--avatar-radius` | `var(--radius-full)` | — | Community/rail plates use `var(--radius-lg)` (8 px) |
| `--avatar-bg` | `var(--avatar-bg-cordial)` (`#B02042`) | — | Phase 1 monogram fill (profile image overrides when loaded) |
| `--avatar-border` | `var(--border-width-ink) solid var(--color-border-ink)` | — | 1.5 px ink ring on header/profile avatars (not on tiny inline avatars) |
| `--avatar-shadow` | `var(--shadow-print-2)` | — | Hard print offset on masthead/profile avatars only; never every inline avatar |
| `--avatar-size-xs` | 20 px | — | Compact rows, typing context |
| `--avatar-size-sm` | 28 px | — | Message author gutter, compact rows |
| `--avatar-size-md` | 40 px | — | Lists, member list, user panel |
| `--avatar-size-lg` | 48 px | — | Friends list, profile header |
| `--avatar-size-xl` | 80 px | — | Profile view |
| `--avatar-size-2xl` | 112 px | — | Call overlay ringing / incoming |
| `--avatar-presence-dot` | 12 px on avatars ≥ 40 px; 10 px on smaller | — | Cutout ring 2 px `--color-presence-ring` |
| `--avatar-presence-badge` | 18 px on avatars ≥ 40 px; 14 px on smaller | — | Voice/call glyph badges |
| `--badge-height-sm` | 18 px | — | Role/status stamps, "Coming later" stamps |
| `--badge-height-md` | 24 px | — | Tab/count badges |
| `--badge-radius` | `var(--radius-xs)` (2 px) | — | **Stamp badge, rectangle** for roles, statuses and counts; never pill |
| `--badge-border` | `var(--border-width-ink) solid var(--color-border-ink)` | — | Stamp outline on role/status/`Coming later` badges; counts may use a borderless tonal fill |
| `--badge-shadow` | `var(--shadow-print-1)` (1px 1px 0) | — | Hard print offset on stamp badges (`Coming later`, roles on slips); count stamps inside dense lists may use `--shadow-print-0` |
| `--badge-font` | `overline` Azeret Mono 12/16, 600, +0.10em for stamp labels; `caption` UI 12/16, 600, tabular for counts | — | Stamp text uses short uppercase mono: `COMING LATER`, `OWNER`, `ADMIN`; count badges stay numeric and compact |
| `--badge-bg-neutral` | `var(--color-bg-surface-2)` | — | Role "Member", generic tags (with stamp border/shadow) |
| `--badge-fg-neutral` | `var(--color-text-secondary)` | — | — |
| `--badge-bg-brand` | `var(--color-brand-subtle-bg)` | — | "You", active/selected count accent |
| `--badge-fg-brand` | `var(--color-text-brand)` | — | — |
| `--badge-bg-danger` | `var(--color-danger-bg-subtle)` | — | Error tags/counts; use with danger-fg + text, or `--color-danger-solid` for compact white-on-solid count badges |
| `--badge-fg-danger` | `var(--color-danger-fg)` | — | — |
| `--presence-dot-size` | 10 px | — | Inline PresenceIndicator |
| `--presence-icon-size` | 16 px | — | Inline status icon |
| `--presence-label-font` | `caption` (12/16, 400) inline; `body-sm` in member rows | — | — |

**Generated avatar identity fills (8 tested fills, white initials):** all verified ≥ 6.3:1 against white. **Implementation status (Phase 1):** the shipped `Avatar` uses **Cordial** (`--avatar-bg-cordial`) only for generated monograms and shows the profile `avatar_url` image when one is set and loads; there is **no color picker/swatches** in the UI. The remaining fills are approved reserve tokens for future identity surfaces (and already exist in `tokens.css`); they are not exposed as a picker.

| Identity label | Fill | White contrast | Token |
|---|---|---|---|
| Cordial | `#B02042` | 6.71:1 | `--avatar-bg-cordial` |
| Ruby | `#941634` | 8.67:1 | `--avatar-bg-ruby` |
| Brick | `#A8321D` | 6.69:1 | `--avatar-bg-brick` |
| Honey | `#85520A` | 6.54:1 | `--avatar-bg-honey` |
| Pine | `#196642` | 6.95:1 | `--avatar-bg-pine` |
| Teal | `#1A5965` | 7.89:1 | `--avatar-bg-teal` |
| Olive | `#5D642A` | 6.32:1 | `--avatar-bg-olive` |
| Ink | `#4E433A` | 9.60:1 | `--avatar-bg-ink` |

The same fills work in both themes (deep fills with white initials); avatars are identity colors, not semantic status colors. If a future profile editor exposes identity colors, options must use text labels and a check + ring for the selected state (never color alone), and every fill must keep white initials at ≥ 4.5:1. `Cordial` remains the monogram fallback and default in both cases.

### 12.4 Navigation: Rail, ChannelListItem, Tabs, Menu

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--rail-bg` | `var(--color-bg-sunken)` (`#11100D`) | — | Separates rail from sidebar surface-1 |
| `--rail-item-size` | 48 px | — | 56×56 hit target inside 72 px rail (44×44 min in 64 px compact) |
| `--rail-item-radius` | `var(--radius-lg)` (8 px) | — | Numbered community **plate** (index + monogram); never morphs to a circle |
| `--rail-item-bg` | `var(--color-bg-surface-2)` | — | Inactive plate |
| `--rail-item-bg-hover` | `var(--color-bg-surface-3)` | — | With `--shadow-print-3` / lift on fine pointers |
| `--rail-item-bg-active` | `var(--color-brand-subtle-bg)` (`#35181D`) | — | Active plate: hard print shadow `--shadow-print-3`, 1.5 px border-ink, primary text, Cordial indicator bar |
| `--rail-item-fg` | `var(--color-text-secondary)` | — | Mono index `01` top-left + initials |
| `--rail-item-fg-active` | `var(--color-text-primary)` | — | Initials in primary text; index stays secondary/mono |
| `--rail-item-index-font` | `mono-sm` Azeret Mono 12/16, 500 | — | Two-digit plate index (`01`, `02`) top-left inside/above monogram; `aria-hidden` |
| `--rail-item-unread` | `--motif-drop-sm` (8 px) in `var(--color-drop)` | — | Unread **Drop** at top-right, replacing the old unread dot; ring/cutout 2 px surface behind for legibility |
| `--rail-indicator` | `var(--color-brand-indicator)` (`#EE9EAE`) | — | 4×28 px selected bar (rounded 2 px) + 4×14 px hover bar in the rail margin; Drop handles unread |
| `--sidebar-bg` | `var(--color-bg-surface-1)` | — | — |
| `--sidebar-width` | `var(--layout-sidebar-w)` (240 px) | — | — |
| `--sidebar-header-h` | `var(--layout-header-h)` (56 px) | — | — |
| `--channel-row-height` | 36 px desktop / 48 px touch | — | Row padding 8 px desktop, 12 px touch |
| `--channel-row-radius` | `var(--radius-sm)` (4 px) | — | Ledger row inset 8 px; no floating-card look; row height stays 36 px / 48 px touch |
| `--channel-row-bg-hover` | `var(--color-bg-hover)` | — | Hover adds a ruled underline/tint, no shadow |
| `--channel-row-bg-selected` | `var(--color-bg-selected)` | — | Plus 2 px Cordial edge marker (drawn as inset pseudo-element), primary text and mono index |
| `--channel-row-fg` | `var(--color-text-secondary)` | — | Channel hash icon stays neutral |
| `--channel-row-fg-selected` | `var(--color-text-primary)` | — | — |
| `--channel-row-index` | `mono-sm` Azeret Mono 12/16, 450, muted | — | Two-digit index `01` before the `#`/volume icon; `aria-hidden`; ~22 px column |
| `--channel-unread-drop` | `--motif-drop-sm` (8 px) in `var(--color-drop)` | — | Unread **Drop** before/after the channel name; unread name still uses primary + 600 weight + accessible "unread" text |
| `--channel-unread-count-bg` | `var(--color-bg-surface-3)` or `var(--color-brand-subtle-bg)` | — | Rectangular count stamp `caption` tabular 600, `radius-xs` 2 px, 1.5 px border-ink optional |
| `--tab-height` | 40 px desktop / 44 px touch | — | — |
| `--tab-fg` | `var(--color-text-secondary)` | — | — |
| `--tab-fg-active` | `var(--color-text-primary)` | — | — |
| `--tab-indicator` | 2 px `var(--color-brand-indicator)` | — | Underline; selected tab also weight 600 + `aria-selected`; rectangular, no pill tab backgrounds |
| `--tab-bg-hover` | `var(--color-bg-hover)` | — | Underline grow/wash only |
| `--menu-bg` | `var(--color-bg-surface-2)` | — | Portaled dropdown, opaque |
| `--menu-border` | `var(--border-width-ink) solid var(--color-border-ink)` | — | 1.5 px full ink outline |
| `--menu-radius` | `var(--radius-md)` (6 px) | — | — |
| `--menu-shadow` | `var(--shadow-print-4)` (4px 4px 0) | — | Hard print offset; no blur |
| `--menu-item-height` | 36 px desktop / 44 px touch | — | Rows separated by 1 px `border-subtle`; no nested rounded rows |
| `--menu-item-radius` | `var(--radius-xs)` (2 px) on hover wash | — | Inset 4 px; destructive item at bottom after a 1.5 px rule |
| `--menu-item-bg-hover` | `var(--color-bg-surface-3)` | — | — |
| `--menu-item-fg` | `var(--color-text-primary)` | — | — |
| `--menu-item-fg-danger` | `var(--color-danger-fg)` | — | Destructive items include icon + text, separated at bottom |

### 12.5 Overlays: Modal, BottomSheet, Toast, Tooltip

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--modal-bg` | `var(--color-bg-surface-1)` (`#1D1915`) | — | A pasted paper leaf on the scrim; use surface-1 so inner surface-2 controls separate |
| `--modal-border` | `var(--border-width-ink) solid var(--color-border-ink)` | — | 1.5 px full ink outline |
| `--modal-radius` | `var(--radius-lg)` (8 px) | — | — |
| `--modal-shadow` | `var(--shadow-print-5)` (5px 5px 0) | — | Hard print offset, no blur |
| `--modal-pad` | 24 px | — | 16 px + safe areas on mobile full-screen sheets |
| `--modal-max-w-sm` | 400 px | — | Join dialog, confirms |
| `--modal-max-w-md` | 420 px | — | Profile, auth-like dialogs |
| `--modal-max-w-lg` | 720 px | — | Settings |
| `--modal-max-w-xl` | 760 px | — | Community settings |
| `--sheet-bg` | `var(--color-bg-surface-1)` | — | Paper sheet; inner controls use surface-2 |
| `--sheet-border` | `var(--border-width-ink) solid var(--color-border-ink)` | — | Top + side ink outline |
| `--sheet-radius` | `var(--radius-xl)` top corners only (10 px) | — | Bottom sheet; bottom corners 0 |
| `--sheet-shadow` | `var(--shadow-print-5)` | — | Hard print offset (top/left visible on sheet) |
| `--sheet-handle` | 36×4 px, `var(--color-border-ink)`, radius-xs 2 px | — | Decorative drag affordance (a 4 px rule, not a pill) |
| `--sheet-max-h` | 80dvh | — | Voice sheet; confirm/action sheets size to content |
| `--sheet-pad-bottom` | `calc(16px + var(--layout-safe-bottom))` | — | Safe-area aware |
| `--toast-bg` | `var(--color-bg-surface-2)` | — | A small pasted note strip |
| `--toast-border` | `var(--border-width-ink) solid var(--color-border-ink)` | — | 1.5 px ink outline |
| `--toast-radius` | `var(--radius-md)` (6 px) | — | — |
| `--toast-shadow` | `var(--shadow-print-4)` | — | Hard print offset; no blur |
| `--toast-pad` | 10 px 12 px | — | Min-height 44 px touch |
| `--toast-fg` | `var(--color-text-primary)` | — | — |
| `--toast-accent-danger` | `var(--color-danger-fg)` | — | Leading icon for errors |
| `--toast-accent-success` | `var(--color-success-fg)` | — | Leading icon for success |
| `--tooltip-bg` | `var(--color-bg-tooltip)` | — | Inverse |
| `--tooltip-fg` | `var(--color-text-tooltip)` | — | — |
| `--tooltip-radius` | `var(--radius-xs)` (2 px) | — | Tiny label stamp |
| `--tooltip-pad` | 6 px 8 px | — | — |
| `--tooltip-font` | Azeret Mono `mono-sm` (12/16, 450) for shortcut labels; UI `caption` (12/16, 400) for prose hints | — | Shortcut labels are mono; plain explanations stay UI sans |
| `--tooltip-shadow` | `var(--shadow-print-2)` | — | Hard 2 px offset; optional 1.5 px border-ink |

### 12.6 Messages, Composer, Banners, Empty/Error states

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--message-row-pad-x` | 16 px | — | Ledger row horizontal padding; **no bubble background, no rounded container** |
| `--message-row-pad-y` | 6 px | — | New message group starts with 12 px top padding; grouped lines use 2 px |
| `--message-margin-w` | 56 px desktop / 0 px mobile | — | Left timestamp margin column (desktop); mobile puts mono time inline in the author line / top-right of the row |
| `--message-avatar-size` | `var(--avatar-size-md)` (40 px) | — | Monogram stamp on first message of a group only (outlined ink, no fill beyond Cordial monogram ring); grouped rows omit it and keep body aligned |
| `--message-gutter` | 10 px | — | Avatar-to-body gap; grouped body stays aligned to this column |
| `--message-hover-bg` | `rgba(244, 238, 227, 0.04)` | `rgba(41, 32, 25, 0.04)` | Flat row wash on hover and `:focus-within`; no card lift |
| `--message-action-bar-bg` | `var(--color-bg-surface-2)` | — | Stamp action cluster at row top-right: 28 px square stamp buttons (`radius-sm`, 1.5 px ink outline, `--shadow-print-1`); hover/focus on desktop shows Copy + More; one-line row or small bar, never a floating pill |
| `--message-author-fg` | `var(--color-text-primary)` | — | `label-md` UI 14/20, 600; no coloured usernames |
| `--message-body-fg` | `var(--color-text-primary)` | — | `body-lg` 16/24; plain text, left-aligned in one column |
| `--message-time-fg` | `var(--color-text-muted)` | — | `mono-sm` Azeret Mono 12/16, 450, tabular in margin; grouped hover time appears in margin |
| `--message-edited-fg` | `var(--color-text-muted)` | — | `(edited)` in `caption` UI with full timestamp in accessible description |
| `--message-tombstone-fg` | `var(--color-text-muted)` | — | Ledger strike: Trash2 16 px + "This message was deleted." in italic UI 16/24, with a 1 px muted rule running through the row; no bubble, no actions |
| `--message-highlight-bg` | `var(--color-brand-subtle-bg)` | — | Brief jump-to-message flat tint + 2 px Cordial margin bar (no flashing) |
| `--message-new-divider` | `var(--color-drop)` (`#EE9EAE` / `#941634`) + 1 px line | — | "NEW" mono overline with a small Drop at the rule start; text + rule, not colour alone |
| `--date-divider-line` | `var(--color-border-subtle)` | — | 1 px horizontal rule from both sides |
| `--date-divider-fg` | `var(--color-text-muted)` | — | Azeret Mono `mono-sm` 12/16, 500, uppercase `21 DEC 2026` / `TODAY`; no chip background needed |
| `--typing-fg` | `var(--color-text-muted)` | — | UI `caption` text "Alex is typing…" preceded by three 4 px Drops in `--color-drop` (800 ms opacity stagger; static under reduced motion) |
| `--banner-bg` | `var(--color-warning-bg-subtle)` | — | Offline/reconnecting **notice strip** in document flow; flat honey tone, no shadow |
| `--banner-fg` | `var(--color-warning-fg)` | — | WifiOff icon + copy |
| `--banner-border` | `var(--border-width-ink) solid var(--color-warning-fg)` | — | 1.5 px bottom rule only (in-flow strip); no blur/glow |
| `--banner-height` | 40 px min (wraps up to 2 lines mobile) | — | — |
| `--banner-pad-x` | 16 px desktop / 12 px mobile | — | — |
| `--empty-state-seal-size` | `var(--motif-seal-md)` (64 px) default; `lg` (88 px) on tall page states | — | `CordialSeal` replaces the old icon-in-a-circle; Drop + Measure live inside the sealed ring |
| `--empty-state-folio-fg` | `var(--color-text-muted)` | — | Azeret Mono `overline` folio above the heading (`PLATE 01`, `FIRST PAGE`) with a 16 px Drop lead; optional, one line only |
| `--empty-state-title-fg` | `var(--color-text-primary)` | — | Fraunces `display-sm` (28/34, 600, WONK 1) for page empty states; UI `heading-md` sans for compact inline/section variants |
| `--empty-state-body-fg` | `var(--color-text-secondary)` | — | UI `body-md`, max-width 40ch, centered |
| `--empty-state-action` | Stamp `primary` button + optional text link | — | Button labels/copy unchanged from UX_SPEC §6.3 |
| `--error-state-bg` | `var(--color-danger-bg-subtle)` inline panel / `var(--color-bg-surface-1)` full-screen slip | — | Inline error panels are tonal vermilion cards with 1.5 px `--color-danger-fg` outline and 2 px hard shadow, or a bordered slip for full-screen failures |
| `--error-state-fg` | `var(--color-danger-fg)` | — | Paired with TriangleAlert + text + explicit retry stamp; never Drop/Cordial colour |

### 12.7 Voice and calls

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--voice-bar-bg` | `var(--color-bg-surface-2)` | — | Docked **ON AIR transmission strip** (not a floating card), full width of its grid area, radius 0 |
| `--voice-bar-border` | `var(--border-width-ink) solid var(--color-border-ink)` | — | 1.5 px top rule only; no blur/shadow on desktop |
| `--voice-bar-h` | 64 px desktop / 56 px mobile | — | — |
| `--voice-bar-pad-x` | 16 px desktop / 8 px mobile | — | — |
| `--voice-bar-shadow` | `none` desktop; `var(--shadow-print-3)` mobile mini-bar only | — | Mini-bar docks above tab bar/gesture edge as a stamped strip |
| `--voice-bar-onair-fg` | `var(--color-presence-voice)` (`#F2C15C` / `#85520A`) | — | `ON AIR` in Azeret Mono `overline` + 8×8 px honey tally square (`--voice-onair-tally`); never the Cordial Drop |
| `--voice-bar-channel-font` | Fraunces `headline` 22/28 desktop; UI `heading-sm` 16/24 mobile | — | Channel name in the strip; keep participant/status text in UI sans and counts in Azeret Mono |
| `--voice-onair-tally` | 8×8 px, 2 px radius, `var(--color-presence-voice)` | — | Square tally light in front of ON AIR (ON = filled honey; Reconnecting = outlined honey + spinner; never flashes) |
| `--voice-connected-accent` | `var(--color-presence-voice)` (`#F2C15C` / `#85520A`) | — | Tally + status text "Voice connected · 2 connected" |
| `--voice-tile-bg` | `var(--color-bg-surface-2)` | — | Participant slab resting flat on content surface-1 |
| `--voice-tile-border` | `var(--border-width-ink) solid var(--color-border-subtle)` | — | 1.5 px quiet outline; speaker state adds `--color-presence-speaking` ring |
| `--voice-tile-radius` | `var(--radius-md)` (6 px) | — | Slab, not a card-in-card; tile contains avatar stamp, name, Measure/honey active ticks, mute state |
| `--voice-tile-speaking-ring` | 2 px `var(--color-presence-speaking)` (`#EE9EAE` / `#941634`) | — | Static ring under reduced motion; subtle pulse otherwise. Pair with `CordialMeasure` honey ticks for level |
| `--voice-tile-muted-fg` | `var(--color-text-secondary)` with `MicOff` + visible "Muted" | — | Mute icon uses text-secondary, not danger; muted is not an error and must not be mistaken for destructive red |
| `--call-overlay-bg` | `var(--color-stage-bg)` (`#11100D`) | same | Full-viewport stage; stays dark in both themes |
| `--call-card-bg` | `var(--color-stage-surface)` (opaque fallback `#27211B`) | same | Incoming/outgoing/active-voice card on stage |
| `--call-card-fg` | `var(--color-stage-text)` | same | — |
| `--call-card-fg-secondary` | `var(--color-stage-text-secondary)` | same | — |
| `--call-card-radius` | `var(--radius-xl)` (10 px) desktop / 0 mobile full-bleed | — | Stage card uses 1.5 px `--color-border-ink` outline + `--shadow-print-5`; incoming/outgoing shows mono `INCOMING CALL`/`RINGING` overline + honey square tally, active shows `ON AIR` + tally, title in Fraunces `headline` |
| `--call-card-border` | `var(--color-border-ink)` | — | 1.5 px ink outline for the card on stage |
| `--call-card-shadow` | `var(--shadow-print-5)` | same | Hard offset on stage; no blur |
| `--call-control-size` | 52 px desktop / 56 px mobile | — | Mute/camera controls; circular controls are allowed here only |
| `--call-end-size` | 52 px desktop / 60 px mobile | — | End call |
| `--call-control-bg` | `#27211B` (`neutral-925`) | same | On stage; circular overlay controls only, 1.5 px `--color-border-ink` outline + `--shadow-print-2` hard offset; press 90 ms |
| `--call-control-fg` | `var(--color-stage-text)` | same | — |
| `--call-control-active-bg` | `var(--color-brand-solid)` (`#B02042`) | same | Only for a positive toggled-on state (camera on) if color is used; prefer icon + state text |
| `--call-control-off-bg` | `var(--color-bg-surface-3)` (`#322A22`) | same | Mute/camera off: neutral circle + slash icon + state text; no danger color |
| `--call-end-bg` | `var(--color-danger-solid)` (`#A8321D`) | same | Solid vermilion, white PhoneOff icon, explicit "End call" label |
| `--call-decline-bg` | `var(--color-danger-bg-subtle)` (`#3D1B12`) | same | Tonal Decline with danger-fg PhoneOff + label (keeps brand accent on Accept) |
| `--call-duration-fg` | `var(--color-stage-text-muted)` | same | Tabular numerals |
| `--call-selfview-border` | 2 px `rgba(244, 238, 227, 0.72)` | same | Over video |
| `--call-scrim` | `var(--color-stage-scrim)` | same | Functional neutral ink legibility scrim only |

### 12.8 Community settings / Invite code

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--invite-code-bg` | `var(--color-bg-sunken)` | — | Copyable code field |
| `--invite-code-fg` | `var(--color-text-primary)` | — | `mono-md`, letter-spacing 0.06em |
| `--invite-code-border` | `var(--border-width-ink) solid var(--color-border-ink)` | — | 1.5 px stamp outline; ≥ 10:1 dark / ≥ 11:1 light |
| `--invite-code-radius` | `var(--radius-sm)` (4 px) | — | — |
| `--invite-code-shadow` | `var(--shadow-print-2)` | — | Hard 2 px offset, optional inside slips |
| `--invite-code-font` | `mono-md` Azeret Mono 14/20, 500, +0.06em | — | Invite/registration code values |
| `--invite-code-height` | 48 px | — | — |
| `--danger-zone-bg` | `var(--color-danger-bg-subtle)` | — | Owner-only delete section (single flat tonal block, 1.5 px danger-fg outline, no nested cards) |
| `--danger-zone-border` | `var(--border-width-ink) solid var(--color-danger-fg)` | — | 1.5 px high-visibility danger outline |
| `--danger-zone-fg` | `var(--color-danger-fg)` | — | — |
| `--danger-zone-radius` | `var(--radius-sm)` (4 px) | — | — |
| `--settings-nav-width` | 184 px desktop; horizontal tabs on mobile | — | — |
| `--settings-row-min-h` | 56 px | — | — |

### 12.9 Cordial Press compositions — auth poster/slip, Phase 1 shell

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--poster-bg` | `var(--color-bg-canvas)` (with measure grid) | `var(--color-bg-canvas)` (with measure grid) | Auth left leaf / mobile masthead backdrop; measure-grid pattern `--pattern-*` only |
| `--poster-pad` | `clamp(32px, 5vw, 64px)` | — | Inner padding; text column starts after `--pattern-margin-offset` |
| `--poster-tagline-font` | `poster` (Fraunces clamp 40–64 px / 0.98) desktop; `display-sm` (28/34) on mobile | — | Stacked tagline "Private communication, without the bloat." |
| `--poster-watermark-fg` | `rgba(238, 158, 174, 0.22)` | `rgba(148, 22, 52, 0.16)` | Decorative Drop watermark `aria-hidden`, bottom-right/behind poster text, `--motif-drop-watermark`; never behind form fields and never used for functional marks |
| `--poster-folio` | `overline` in `var(--color-text-muted)` | — | Footer line `PRIVATE CORDIAL · SMALL CIRCLE · EST. 2026`; one line |
| `--slip-bg` | `var(--color-bg-surface-2)` (`#27211B`) | `var(--color-bg-surface-1)` (`#FFFDF8`) | Auth invitation slip / leaves; opaque |
| `--slip-border` | `var(--border-width-ink) solid var(--color-border-ink)` | — | 1.5 px full ink outline |
| `--slip-radius` | `var(--radius-sm)` (4 px) | — | Auth slip and Phase 1 leaves |
| `--slip-shadow` | `var(--shadow-print-5)` (5px 5px 0) | — | Desktop auth slip; mobile slips use `--shadow-print-3` |
| `--slip-spine` | `4px solid var(--color-brand-solid)` at left edge | — | Optional flat Cordial spine strip inset along the slip's left border (auth invitation slip only; not a shadowed left-border card, not on shell leaves) |
| `--slip-pad` | 24 px desktop / 18 px mobile + safe areas | — | Inner padding |
| `--slip-overline-fg` | `var(--color-text-muted)` | — | Azeret Mono `overline`: `VIMTO CORDIAL Co. — INVITATION No. 01` / `MEMBERSHIP · PRIVATE CELLAR` / `PROFILE · 01` |
| `--slip-heading-font` | Fraunces `display-sm` 28/34 auth; `display-lg` 32/38 for "You're in" desktop; `headline` 22/28 for Profile | — | Not UI headings; keep message labels in UI sans |
| `--slip-summary-stamp` | `overline` text `var(--color-text-brand)` on `var(--color-brand-subtle-bg)`, `var(--radius-xs)`, 1.5 px `var(--color-brand-border)`, no shadow | — | `RETURNING MEMBER` / `NEW MEMBER` small stamp at slip top-right |
| `--wordmark-size-masthead` | 26 px desktop / 22 px mobile | — | Wordmark in authenticated header; minimum 20 px for tittle |
| `--shell-masthead-bg` | `var(--color-bg-canvas)` | — | Header sits on canvas, not a raised card |
| `--shell-masthead-border` | `var(--border-width-ink) solid var(--color-border-ink)` | — | 1.5 px bottom rule |
| `--shell-leaf-shadow` | `var(--shadow-print-4)` (4px 4px 0) | — | Welcome and Profile leaves; on mobile use `--shadow-print-3` |
| `--shell-colophon-border` | `1px solid var(--color-border-subtle)` | — | Footer top hairline; mono server line + Retry stamp ghost; no fake issue numbers — use real app version/health |
| `--shell-memory-note-fg` | `var(--color-text-muted)` | — | Browser memory-only note in `mono-sm`/`caption` with Info icon, placed under masthead |
| `--shell-control-max-w` | 360 px mobile / auto desktop | — | Primary stamps full-width on mobile (`size="lg"`, 48 px), auto width desktop |
| `--status-band-success-bg` | `var(--color-success-bg-subtle)` | — | Inline saved band "Profile updated.": 1.5 px `var(--color-success-fg)` outline, success-fg Check icon + text, `var(--radius-sm)`, `var(--shadow-print-1)`; not a toast |
| `--status-band-danger-bg` | `var(--color-danger-bg-subtle)` | — | Inline error band: 1.5 px `--color-danger-fg` outline, danger-fg text, TriangleAlert icon, `radius-sm` |
| `--auth-copy-max-w` | 46ch | — | Subtitle/tagline measure so text never runs the width of the poster |

---

## 13. Implementation checklist (for the frontend `tokens.css` reconciliation)

1. Declare all primitives on `:root` (theme-independent).
2. Declare semantic tokens for dark on `:root, [data-theme="dark"]`; declare light overrides under `[data-theme="light"]`.
3. Declare component tokens in the same theme scopes; light overrides only where listed or where a semantic alias automatically resolves.
4. Add local `@font-face` declarations for BOTH bundled OFL fonts: Fraunces (`fraunces-latin-full-normal.woff2`, 121,016 bytes, `font-weight: 100 900`, `font-display: swap`) and Azeret Mono (`azeret-mono-latin-wght-normal.woff2`, 26,164 bytes, `font-weight: 100 900`, `font-display: swap`); ship each `OFL.txt`; no external font/CDN requests. Do not bundle Inter/Space Grotesk/Poppins/Montserrat.
5. Expose breakpoints as constants used in `@media` conditions (reuse exact values from §9; custom properties do not work inside media queries).
6. Add global helpers: `.visually-hidden` (clip-path pattern) and a `:focus-visible` default using `--focus-ring` with `--focus-ring-offset`.
7. Add a `prefers-reduced-motion: reduce` query that zeroes non-essential transitions/animations and disables transforms/pulses; verify the speaking ring becomes static and sheets appear without sliding.
8. Use `font-variant-numeric: tabular-nums` for timestamps, call durations, counters, and invite codes; fall back to `--font-mono` if a platform font cannot supply tabular figures.
9. Ban raw hex values outside the token file; add a lint/check once the frontend has a CSS layer. Do not allow cool-tinted neutrals, gradient text/buttons, blurred/glowing shadows, glass panels, or pill-shaped controls in component CSS. Print shadows must use `--shadow-print-*` with `--color-print-shadow` (0 blur, solid offset).
10. Re-run contrast verification in CI if any token changes: key text pairs ≥ 4.5:1, UI boundaries/focus/presence ≥ 3:1, both themes. §2.5 is the baseline. Also check the destructive tonal treatments still include an icon and explicit verb.
11. Restyle the Phase 1 screens in `apps/desktop` directly from this file: Splash (seal + Measure loader), Login/Register (poster + invitation slip, numbered Azeret labels, ruled fields, code stamp box, stamp primary/secondary and switch link), authenticated shell (masthead + two leaves + colophon health line, numbered "You're in" rows with stamp `Coming later` badges, Profile slip with ruled fields/counter/status band), and regenerate `.ico`/Android adaptive icons from the Drop artwork in §3.3. No ad-hoc palette values.
12. Font utilities: ship semantic classes/utilities for `overline`, `mono-md`, `mono-sm`, `poster`, `display-*` and `headline`/masthead roles so components never hardcode fonts. Add `font-variant-numeric: tabular-nums` on mono/timestamps/counters; keep Azeret Mono out of `p`/message body rules.
13. Motifs: implement `CordialDrop`, `CordialMeasure`, `CordialSeal` as tiny inline SVGs per `BRAND.md` §3 (viewBox 24/22×16, `aria-hidden`, `focusable="false"`, `currentColor`); add `Wordmark` with dotless `ı` + tittle. No icon-font glyph for the Drop.
14. Press interaction: implement the shared stamp state table (§7) with `--duration-press` 90 ms, `--press-lift` hover on fine pointers only, `--press-down` active, shadow steps via `--shadow-print-*`; reserve 6 px gutters in overflow containers; reduced-motion disables transform/shadow animation but keeps fill/outline changes and focus ring. Verify the 2 px focus outline is never hidden by the print shadow.
15. Verify motif/pattern placement against §10.1 and `BRAND.md` before merging: Drop not used as a status/presence/bullet; Measure only as voice/typing/Splash meter; numbered indices only on real sequences and `aria-hidden` where redundant; pattern only on poster/Splash/empty backdrops; no pattern behind text.
