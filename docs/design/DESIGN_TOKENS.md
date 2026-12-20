# Vimto Design Tokens

**Status:** Phase 0 design baseline — revised visual identity  
**Direction:** **Cordial Ink** (warm ink / oat-paper neutrals + one deep cordial-red accent; dark-first, light mapped)  
**Theme policy:** **Dark-first.** Dark is the default shipped experience. A complete light mapping is provided for a later theme option or explicit user choice; v1 ships dark and does not auto-switch unless the product enables it.  
**Authority:** This file is the single source of truth for the frontend's `tokens.css` reconciliation. Hex values, variable names, type roles, sizes, radii, shadows, motion, and z-index are normative.  
**Related:** `docs/design/UX_SPEC.md`, `docs/design/COMPONENTS.md`, `docs/design/WIREFRAMES.md`.

---

## 0. Visual direction & anti-slop guardrails

### 0.1 Direction: "Cordial Ink"

Vimto is a fruit-cordial name: concentrated, warm, made to be shared around a table. The old generic accent direction was rejected by the owner as templated. **Cordial Ink** replaces it with a deliberately authored system built on three restrained ingredients:

1. **Warm ink and unbleached paper.** Dark surfaces are warm charcoal/brown-black (`#171411` canvas, `#1D1915` surface-1) with hue ≈ 30°, not pure black and not cool grey. Light surfaces are oat/paper neutrals (`#F4EEE3` canvas, `#FFFDF8` surface-1) with the same warm bias. All neutrals are hue 27–40° at low chroma; no cool-tinted neutrals.
2. **One deep red-fruit accent: "Cordial" (hue ≈ 346°).** A ruby-carmine red (`#B02042` dark solid, `#941634` light solid) is the only brand fill. It appears on primary actions, selected navigation, links, and focus — never as a gradient, glow, or decorative wash across large surfaces. Honey amber is a secondary functional hue used only for warning and in-voice presence.
3. **Quiet UI, character at the edges.** Interface text uses native platform UI faces (Segoe UI Variable on Windows, Roboto on Android) at an efficient chat density. Character comes from a single bundled open-source display face, **Fraunces**, used only for the wordmark, auth brand moment, and empty-state headings. No template display fonts.

The layout, flows, copy, component inventory, and accessibility behavior from the Phase 0 baseline are unchanged. This revision changes the visual language only.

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

### 0.3 Chat / community app norms adopted (desktop + Android)

- **Content-first density.** Messages are the product. Chrome stays quiet: rail, sidebar, header, composer. No dashboard-style cards inside chat. Message body is 16 px with 24 px line-height; density comes from 2–8 px row spacing, not 12–13 px text.
- **Untinted or warm-tinted surfaces; no cool cast.** Hierarchy comes from small surface-value steps (rail darkest, chat mid, raised cards lighter) plus 1 px hairlines. Depth is limited to floating layers (menus, dialogs, sheets, call stage).
- **One chromatic accent.** Cordial red marks primary action, active navigation, unread/selected state, and focus. Status colors (green, honey, vermilion, teal) carry meaning only; they are never decorative.
- **Quiet chrome.** Channel names, buttons, and tabs are secondary/primary text on neutral surfaces; no gradient headers, ornate borders, glass panels, or glowing dividers.
- **Platform-native UI type.** Windows 11 gets Segoe UI Variable; Android gets Roboto. Zero font requests for UI text, no layout shift, native numerals and hinting.
- **Touch and keyboard are peers.** Desktop uses hover/focus affordances, keyboard shortcuts, and compact 36–40 px controls; Android uses ≥44 px targets, bottom sheets, and 16 px inputs. Both share the same tokens and copy.
- **Restrained shape and motion.** 6 px default control radius, 8 px cards/tiles, 12 px overlays; pill radius reserved for avatars, dots, and count badges. Motion is fast (90–240 ms), functional, and disabled under reduced motion.

### 0.4 Do / Don't guardrails

**Do**

- Start every screen in grayscale: hierarchy must work through surface tint, spacing, weight, and size before Cordial red is added.
- Use **Cordial red as a fill only** on the primary action per region (Join voice, Sign in, Accept, Send when active, Join with code, active tab indicator, selected rail marker, link text, focus ring).
- Use **vermilion tonal treatments + icon + explicit verb** for destructive actions, reserving solid vermilion for the final destructive commitment (End call while active, Delete/Kick/Rotate confirm).
- Keep dark surfaces warm and layered: `#171411 → #1D1915 → #27211B → #322A22`. Use spacing and 1 px `border-subtle` separators before adding shadows.
- Use Fraunces only for the wordmark, auth brand line, and empty-state titles (plus the app icon's letterform). Set it via the bundled variable font with explicit optical-size/wonk settings.
- Use one icon family (Lucide outline, 1.5–1.75 px strokes at 16–24 px) and pair every status icon with a text label in real UI.
- Keep surfaces flat at rest. Floating layers cast one restrained shadow and gain a hairline border; nothing casts a colored glow.
- Keep transitions ≤ 240 ms on transform/opacity/color; honor `prefers-reduced-motion`; never animate every section in.

**Don't**

- **No cool synthetic gradient accents** (the conventional default-AI red-blue gradient family) and **no cool red-blue hue as brand or as a neutral tint**. Neutrals must stay warm (hue 27–40°) or neutral; dark surfaces stay warm charcoal, never pure black or cool black.
- **No neon glow, colored shadows, gradient text, gradient buttons, glassmorphism, blurred orbs, decorative blobs, grain overlays, or stock 3D shapes.**
- **No emoji as icons**, no mixed outline/filled icon sets, no icon fonts.
- **No pill-shaped buttons, tabs, inputs, or badges beyond avatars, presence dots, and compact count badges.** Count badges use `radius-full`; role/status tags use `radius-sm` (4 px).
- **No cards inside cards**, no decorative left-border "accent cards", no three-identical-feature-card rhythm. Lists live directly on the pane surface; grouped settings use hairlines and spacing, not nested boxes.
- **No template display sans** (Inter, Space Grotesk, Poppins, Montserrat) and no second display family.
- **Avoid the late-2026 "tasteful warm" template:** cream canvas + serif headlines + terracotta accent + italic emphasis + hairline-everything. Cordial Ink is ink-first, carmine-red (not terracotta), and confines serif type to the wordmark/auth/empty states.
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
| Shape/treatment | Filled primary button, active tab underline, rail indicator, selected row tint, text link | Outline/tonal button with icon + verb at entries; solid vermilion only in confirm dialogs and End call while active |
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
| `--primitive-cordial-950` | `#45101E` | Deep cordial ink (app-icon edge/shadowless border if needed) |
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
| `--color-bg-surface-2` | `#27211B` (`neutral-925`) | `#EDE5D6` (`neutral-100`) | Elevated cards, modals, secondary buttons, sheet surface |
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
| `--font-mono` | `ui-monospace, "Cascadia Mono", "Cascadia Code", "Roboto Mono", Consolas, "Liberation Mono", monospace` | OS-provided monospace fallbacks; no bundle. | Used only for invite codes, shortcut hints, durations if tabular UI figures are unavailable. |

**Deliberate decisions**

- The UI is **not** set in a template display sans (Inter, Space Grotesk, Poppins, Montserrat are excluded). Segoe UI Variable and Roboto are quiet, legible at chat density, native to the two target platforms, and cost zero bytes. They carry no branding burden.
- Character is concentrated in **Fraunces**, an old-style soft serif with a genuine optical-size axis and a "wonk" switch. It appears only in the wordmark, auth brand line, and empty-state headings. It is never used for buttons, labels, channel names, message text, or every heading — avoiding both "everything is a serif landing page" and the late-2026 cream+serif template.
- `font-display: swap` on Fraunces; the fallback is Georgia/Palatino with slightly tightened tracking. Because the file is local, swap is nearly instantaneous and never blocks text.
- Weights in use: **400** regular, **500** medium, **600** semibold, **700** bold. No 800/900. Do not synthesize italics; there is no italic role in v1.

**Implementation reference (future CSS token layer)**

- `@font-face`: `font-family: "Fraunces"; src: url("./fonts/fraunces-latin-full-normal.woff2") format("woff2"); font-weight: 100 900; font-style: normal; font-display: swap;` (verify relative asset path in the frontend build).
- Display style axes: wordmark `font-variation-settings: "opsz" 120, "wght" 620, "SOFT" 80, "WONK" 1;` and `letter-spacing: -0.02em`. Empty-state/auth display: `"opsz" 72, "wght" 600, "SOFT" 60, "WONK" 1;` Use `font-family: var(--font-display); font-weight: 600;` as fallback for engines without variation support.
- UI stack: `font-family: var(--font-ui); font-optical-sizing: auto; -webkit-font-smoothing: antialiased; text-rendering: optimizeLegibility;`.
- Tabular figures: `font-variant-numeric: tabular-nums` on timestamps, call timers, durations, character counters, and invite codes. If a fallback lacks tabular figures, switch that element to `var(--font-mono)`.

### 3.2 Type scale

| Role token | Family | Size / line-height | Weight | Letter-spacing | Primary uses |
|---|---|---|---|---|---|
| `display-lg` | Fraunces | 32 / 38 px | 600 | `-0.02em` | Auth brand moment, large empty-state title (desktop only), wordmark lockups at large size |
| `display-sm` | Fraunces | 28 / 34 px | 600 | `-0.015em` | Empty-state title (mobile/default), auth sub-brand line |
| `heading-xl` | UI | 24 / 30 px | 700 | `-0.01em` | Modal/page titles: Settings, Community settings, Friends, profile display name |
| `heading-lg` | UI | 20 / 28 px | 600 | `-0.01em` | Dialog titles, call overlay caller name, channel title emphasis |
| `heading-md` | UI | 18 / 26 px | 600 | `0` | Section titles, card headings |
| `heading-sm` | UI | 16 / 24 px | 600 | `0` | Card titles, pane headers, channel names |
| `body-lg` | UI | 16 / 24 px | 400 | `0` | **Message text**, composer input, Android inputs (prevents zoom), readable prose |
| `body-md` | UI | 14 / 22 px | 400 | `0` | Default UI body, helper text, desktop inputs, list secondary lines |
| `body-sm` | UI | 14 / 20 px | 400 | `0` | Dense metadata, bios in cards, inline chips (same 14 px floor, tighter leading) |
| `label-md` | UI | 14 / 20 px | 600 | `0` | Button labels, field labels, active tabs, menu item emphasis |
| `label-sm` | UI | 12 / 16 px | 600 | `0.01em` | Badges, small buttons, tabular counts, avatar initials |
| `caption` | UI | 12 / 16 px | 400 | `0.01em` | Timestamps, helper text, counters, "(edited)" markers, keyboard hints |
| `overline` | UI | 12 / 16 px | 700 | `0.08em`, uppercase | Group labels: `TEXT CHANNELS`, `VOICE CHANNELS`, `MEMBERS — 8` (short strings only) |
| `mono-md` | Mono | 14 / 20 px | 500 | `0.06em` | Invite codes in displays/copy fields |
| `mono-sm` | Mono | 12 / 16 px | 400 | `0.02em` | Shortcut hints, diagnostic/version text, fallback timers |

**Rules**

- Minimum text size: **14 px** for all UI text, messages, labels, list content; **12 px** for captions, timestamps, badges, and the overline role. No 10–11 px text.
- Line height: body 1.5 (16/24); dense metadata 1.43 (14/20); headings 1.20–1.28; display 1.19–1.21.
- Headings use weight and size rather than color; secondary/muted colors are reserved for genuinely secondary information. Do not set entire panels in muted text.
- Line length: message/prose containers cap at `72ch`; bios/settings text at `60ch`. Messages keep 16 px horizontal padding.
- Truncation: names, usernames, channel names, and previews truncate with ellipsis and expose the full string via accessible name/title or profile. Never truncate errors, destructive-action copy, or helper text needed to complete a task.
- On Android, inputs use `body-lg` (16 px) minimum; OS font scaling applies; layouts wrap, not clip, at 200% text scale.
- Long words/usernames/messages wrap with `overflow-wrap: anywhere`; invite codes wrap at group separators.
- Only uppercase role is `overline`; avoid uppercase labels elsewhere.

### 3.3 Wordmark, app icon, and brand expression

- **Wordmark:** "Vimto" set in Fraunces 600, `opsz` 120, `SOFT` 80, `WONK` 1, `letter-spacing: -0.02em`. Color: cream `#F4EEE3` on ink `#1D1915`; Cordial `#941634` on paper `#FFFDF8`. No tagline lockup inside the wordmark; the tagline "Private communication, without the bloat." is plain UI/body copy.
- **Mark/emblem:** optional small 24–28 px flat square with 6 px radius in Cordial `#B02042`, carrying a cream `V` cut from the display face. No gradients, glows, rings, or orbiting dots.
- **App icon (Windows `.ico` 16–256 px; Android adaptive icon):**
  - Primary Android adaptive background: flat Cordial `#B02042` (etch-free, no gradient); foreground: cream `#F4EEE3` Fraunces `V` (WONK 1, SOFT 60) within the central 66% safe zone; no text besides the monogram.
  - Windows icon: flat warm-ink `#1D1915` field with a cream `#F4EEE3` `V` and a small 8% Cordial `#B02042` corner notch or dot as the only accent; must read at 16 px and 24 px in the taskbar. No drop shadow baked into the icon; the OS supplies window chrome shadows.
  - Do not use emoji, generic chat-bubble glyphs, sparkles, or glow effects in the icon.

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

Restrained, consistent, and proportional to the element. Pills are reserved, not the default.

| Token | Value | Uses |
|---|---|---|
| `--radius-none` | 0 | Full-bleed panes, dividers, table cells |
| `--radius-xs` | 2 px | Presence cutout rings, checkbox inner checks, tiny swatches |
| `--radius-sm` | 4 px | Badges/tags, tooltips, keyboard hint chips, tiny segmented controls |
| `--radius-md` | 6 px | **Default control radius:** buttons, inputs, textareas, menu items, channel rows, small popovers |
| `--radius-lg` | 8 px | Cards, participant tiles, toasts, rail items (squircle), message-code/invite containers |
| `--radius-xl` | 12 px | Modals, bottom sheets (top corners), call cards/stage insets, auth cards on mobile |
| `--radius-2xl` | 16 px | Auth card (desktop) and the largest panels only |
| `--radius-full` | 9999 px | Avatars, presence dots, count badges, and circular icon buttons in overlays only |

Component mapping: buttons/inputs/menus `radius-md` (6); secondary cards/tiles/toasts `radius-lg` (8); rail icons `radius-lg` (8); role/status tags `radius-sm` (4); count badges `radius-full`; modal `radius-xl` (12); bottom sheet `radius-xl` top corners; **never** pill buttons, pill tabs, or pill inputs. The app icon may use a 22% square corner (Windows) / system mask (Android).

---

## 6. Borders and strokes

| Token | Value | Use |
|---|---|---|
| `--border-width-0` | 0 | None |
| `--border-width-1` | 1 px | Default borders, dividers, card outlines, input/button boundaries |
| `--border-width-2` | 2 px | Focus ring, active tab underline, selected rail indicator (4 px wide bar may be a pseudo-element), speaking ring, self-view inset |
| `--border-width-3` | 3 px | Emphasized speaking ring on large call tiles only |
| `--border-width-4` | 4 px | Rail active indicator bar (4×28 px rounded bar via pseudo-element, not a border) |

- Solid borders only; no decorative dashed borders (there are no drop zones in v1).
- Dividers: 1 px `--color-border-subtle`. Interactive boundaries that are the only affordance use `--color-border-strong`.
- Ghost buttons rest with no border; tonal danger-outline buttons use 1 px `--color-danger-border`.
- Focus: 2 px `--color-focus-ring` outline with 2 px offset.

---

## 7. Elevation and shadows

Dark elevation is carried primarily by **surface step + 1 px hairline**; shadows exist only to separate floating layers from content. No inset glows, neon, or colored shadows. Dark and light share the same layer count.

| Token | Dark value | Light value | Use |
|---|---|---|---|
| `--shadow-0` | `none` | `none` | Flat content, panes, rows, cards at rest |
| `--shadow-1` | `0 1px 2px rgba(0, 0, 0, 0.32)` | `0 1px 2px rgba(41, 32, 25, 0.08)` | Toasts at rest, small lifted chips (rare) |
| `--shadow-2` | `0 8px 20px rgba(0, 0, 0, 0.38)` | `0 8px 20px rgba(41, 32, 25, 0.12)` | Dropdown menus, popovers, mobile mini-bar, drawers |
| `--shadow-3` | `0 18px 48px rgba(0, 0, 0, 0.48)` | `0 20px 48px rgba(41, 32, 25, 0.18)` | Modals, bottom sheets, profile dialog |
| `--shadow-4` | `0 24px 64px rgba(0, 0, 0, 0.56)` | `0 24px 64px rgba(41, 32, 25, 0.22)` | Call overlay stage emphasis only |
| `--shadow-focus` | `0 0 0 2px var(--color-bg-canvas), 0 0 0 4px var(--color-focus-ring)` | same | Alternate focus ring where outline clipping is possible |

- Floating surfaces pair shadow with `1px solid var(--color-border-subtle)` for crisp separation on dark.
- Never place a shadow on text, icons, avatars, or flat list rows. Hover feedback uses background wash and border strength, not lift/shadow.
- No glassmorphism: floating surfaces are opaque (`surface-2`); only scrims are translucent.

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
| `--layout-auth-card-w` | 420 px | Login/Register card width (desktop) |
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
- **Sizes:** 16 px inline with `caption`/`label-sm`; 20 px default inside buttons, menus, inputs, and list leading icons; 24 px for primary navigation (rail, bottom tabs), mobile app bars, call controls, and empty-state icons. Empty-state discs may use a 28–32 px icon inside a 56–72 px neutral surface circle.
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

- **App icon and wordmark:** see §3.3. Never use unicode symbols or emoji as UI icons.

---

## 11. Motion

Motion clarifies spatial change and acknowledges action. It is small, quick, and never required to understand state.

| Token | Value | Use |
|---|---|---|
| `--duration-instant` | `0 ms` | Reduced-motion substitute, immediate state swaps |
| `--duration-fast` | `90 ms` | Hover/pressed color transitions, tooltip fade, toggle thumb |
| `--duration-normal` | `140 ms` | Button/menu fade, tab indicator, toast enter/exit, small popover |
| `--duration-moderate` | `180 ms` | Modal fade/scale (0.98→1), bottom sheet slide, mini-bar slide-up, message enter |
| `--duration-slow` | `240 ms` | Full-screen call overlay fade, large drawer slide |
| `--easing-standard` | `cubic-bezier(0.2, 0, 0, 1)` | General enter/exit movement |
| `--easing-decelerate` | `cubic-bezier(0, 0, 0.2, 1)` | Elements entering (sheets, modals, mini-bar) |
| `--easing-accelerate` | `cubic-bezier(0.4, 0, 1, 1)` | Elements exiting |
| `--motion-ring-pulse` | `2000 ms ease-in-out infinite` | Speaking ring / incoming-call avatar breathing; disabled under reduced motion |
| `--motion-typing-dot` | `1200 ms ease-in-out infinite` (staggered 150 ms) | Typing dots; static under reduced motion |

**Rules**

- Hover/pressed color changes use `--duration-fast`; never animate layout properties (`width`, `height`, `top`, `left`) for hover. Sheets/drawers animate `transform` + scrim `opacity` only.
- Message enter: 140 ms opacity + 4 px translateY, only for newly received messages while pinned to the bottom; never animate history loads or every row on screen entry.
- No bounce, elastic, parallax, infinite decorative loops, or confetti. Speaking/incoming-call pulses are slow opacity/scale-in-ring cues, never >3 Hz.
- **Reduced motion:** under `prefers-reduced-motion: reduce`, set non-essential transition/animation durations to `0.01ms`, disable transforms (no slide/scale/popover scale/ring pulse/typing bounce/skeleton shimmer), and use instant state changes or a plain opacity fade ≤ 100 ms. Progress spinners may remain simple rotating indicators or become static progress text. Toast auto-dismiss timing is unchanged.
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
| `--button-radius` | `var(--radius-md)` (6 px) | — | No pill buttons |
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
| `--button-secondary-border` | `var(--color-border-default)` | — | Decorative separation for secondary actions |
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
| `--button-danger-outline-border` | `var(--color-danger-border)` (`#8A2817`) | — | 1 px tonal boundary |
| `--button-disabled-bg` | `var(--color-bg-surface-3)` | — | — |
| `--button-disabled-fg` | `var(--color-text-disabled)` | — | — |
| `--button-disabled-border` | `transparent` | — | — |

### 12.2 TextField / Textarea / Composer

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--field-bg` | `var(--color-bg-sunken)` (`#11100D`) | — | Resting input |
| `--field-bg-hover` | `var(--color-bg-sunken)` | — | Border strengthens on hover |
| `--field-bg-focus` | `var(--color-bg-sunken)` | — | — |
| `--field-bg-disabled` | `var(--color-bg-surface-3)` | — | — |
| `--field-border` | `var(--color-border-strong)` (`#877664`) | — | ≥ 3:1 boundary |
| `--field-border-hover` | `var(--color-border-strong)` | — | — |
| `--field-border-focus` | `var(--color-border-focus)` | — | Plus 2 px outline; never remove |
| `--field-border-error` | `var(--color-danger-fg)` | — | Paired with icon + message (not color alone) |
| `--field-fg` | `var(--color-text-primary)` | — | — |
| `--field-placeholder` | `var(--color-text-muted)` | — | ≥ 4.96:1 |
| `--field-helper-fg` | `var(--color-text-muted)` | — | — |
| `--field-error-fg` | `var(--color-danger-fg)` | — | — |
| `--field-radius` | `var(--radius-md)` (6 px) | — | — |
| `--field-height-md` | 40 px | — | Desktop single-line |
| `--field-height-touch` | 48 px | — | Android single-line |
| `--field-pad-x` | 12 px | — | 16 px on touch large if needed |
| `--field-pad-y` | 10 px | — | Textarea vertical padding |
| `--field-font` | `body-md` desktop (14/22); `body-lg` Android (16/24) | — | Composer uses `body-lg` on all platforms |
| `--composer-bg` | `var(--color-bg-surface-2)` | — | Composer container on content surface-1 |
| `--composer-field-bg` | `var(--color-bg-sunken)` | — | Inner text field |
| `--composer-radius` | `var(--radius-lg)` (8 px) | — | — |
| `--composer-pad` | 8 px | — | Outer padding around field + send button |
| `--composer-send-size` | 40 px desktop / 44 px touch | — | Send button radius `radius-md` (6 px) |

### 12.3 IconButton, Avatar, Badge, Presence

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--icon-btn-size-md` | 36 px desktop / 44 px touch | — | Hit target; icon 20 px |
| `--icon-btn-size-sm` | 32 px desktop | — | Minimum desktop hit target |
| `--icon-btn-radius` | `var(--radius-md)` (6 px) | — | Round variant uses `var(--radius-full)` only inside overlays/voice bar |
| `--icon-btn-fg` | `var(--color-text-secondary)` | — | Hover → `--color-text-primary` |
| `--icon-btn-fg-active` | `var(--color-text-primary)` | — | — |
| `--icon-btn-bg-hover` | `var(--color-bg-hover)` | — | On surface-2 use `--color-bg-surface-3` variant |
| `--icon-btn-danger-fg` | `var(--color-danger-fg)` | — | — |
| `--avatar-radius` | `var(--radius-full)` | — | Community/rail icons use `var(--radius-lg)` (8 px) |
| `--avatar-size-xs` | 20 px | — | Compact rows, typing context |
| `--avatar-size-sm` | 28 px | — | Message author gutter, compact rows |
| `--avatar-size-md` | 40 px | — | Lists, member list, user panel |
| `--avatar-size-lg` | 48 px | — | Friends list, profile header |
| `--avatar-size-xl` | 80 px | — | Profile view |
| `--avatar-size-2xl` | 112 px | — | Call overlay ringing / incoming |
| `--avatar-presence-dot` | 12 px on avatars ≥ 40 px; 10 px on smaller | — | Cutout ring 2 px `--color-presence-ring` |
| `--avatar-presence-badge` | 18 px on avatars ≥ 40 px; 14 px on smaller | — | Voice/call glyph badges |
| `--badge-height-sm` | 18 px | — | Role/status tags, "Soon" badges |
| `--badge-height-md` | 24 px | — | Tab/count badges |
| `--badge-radius` | `var(--radius-sm)` (4 px) for role/status tags; `var(--radius-full)` for compact count badges | — | No pill everything |
| `--badge-bg-neutral` | `var(--color-bg-surface-3)` | — | Role "Member", generic tags |
| `--badge-fg-neutral` | `var(--color-text-secondary)` | — | — |
| `--badge-bg-brand` | `var(--color-brand-subtle-bg)` | — | "You", active/selected count accent |
| `--badge-fg-brand` | `var(--color-text-brand)` | — | — |
| `--badge-bg-danger` | `var(--color-danger-bg-subtle)` | — | Error tags/counts; use with danger-fg + text, or `--color-danger-solid` for compact white-on-solid count badges |
| `--badge-fg-danger` | `var(--color-danger-fg)` | — | — |
| `--presence-dot-size` | 10 px | — | Inline PresenceIndicator |
| `--presence-icon-size` | 16 px | — | Inline status icon |
| `--presence-label-font` | `caption` (12/16, 400) inline; `body-sm` in member rows | — | — |

**Generated avatar palette (v1, 8 fills, white initials):** all fills verified ≥ 6.5:1 against white. Labels shown in the profile color picker as text options with check icon + ring when selected (never color alone).

| Swatch label | Fill | White contrast | Token |
|---|---|---|---|
| Cordial | `#B02042` | 6.71:1 | `--avatar-bg-cordial` |
| Ruby | `#941634` | 8.67:1 | `--avatar-bg-ruby` |
| Brick | `#A8321D` | 6.69:1 | `--avatar-bg-brick` |
| Honey | `#85520A` | 6.54:1 | `--avatar-bg-honey` |
| Pine | `#196642` | 6.95:1 | `--avatar-bg-pine` |
| Teal | `#1A5965` | 7.89:1 | `--avatar-bg-teal` |
| Olive | `#5D642A` | 6.32:1 | `--avatar-bg-olive` |
| Ink | `#4E433A` | 9.60:1 | `--avatar-bg-ink` |

The primary picker row shows the first six (`Cordial`, `Ruby`, `Brick`, `Honey`, `Pine`, `Teal`); `Olive` and `Ink` are available on wrap/second row in the profile settings. The same fills work in both themes (deep fills with white initials); avatars are identity colors, not semantic status colors.

### 12.4 Navigation: Rail, ChannelListItem, Tabs, Menu

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--rail-bg` | `var(--color-bg-sunken)` (`#11100D`) | — | Separates rail from sidebar surface-1 |
| `--rail-item-size` | 48 px | — | 56×56 hit target inside 72 px rail (44×44 min in 64 px compact) |
| `--rail-item-radius` | `var(--radius-lg)` (8 px) | — | Squircle community icon, not circle-morphing |
| `--rail-item-bg` | `var(--color-bg-surface-2)` | — | Inactive community |
| `--rail-item-bg-hover` | `var(--color-bg-surface-3)` | — | — |
| `--rail-item-bg-active` | `var(--color-brand-subtle-bg)` (`#35181D`) | — | Active community; paired with 4 px indicator + primary text |
| `--rail-item-fg` | `var(--color-text-secondary)` | — | — |
| `--rail-item-fg-active` | `var(--color-text-primary)` | — | Initials in a light neutral; indicator carries brand |
| `--rail-indicator` | `var(--color-brand-indicator)` (`#EE9EAE`) | — | 4×28 px selected bar (rounded 2 px), 4×14 px hover bar, 6 px unread dot when not selected |
| `--sidebar-bg` | `var(--color-bg-surface-1)` | — | — |
| `--sidebar-width` | `var(--layout-sidebar-w)` (240 px) | — | — |
| `--sidebar-header-h` | `var(--layout-header-h)` (56 px) | — | — |
| `--channel-row-height` | 36 px desktop / 48 px touch | — | Row padding 8 px desktop, 12 px touch |
| `--channel-row-radius` | `var(--radius-md)` (6 px) | — | Inset 8 px from sidebar edges |
| `--channel-row-bg-hover` | `var(--color-bg-hover)` | — | — |
| `--channel-row-bg-selected` | `var(--color-bg-selected)` | — | Plus 2 px brand indicator / brand icon + primary text |
| `--channel-row-fg` | `var(--color-text-secondary)` | — | — |
| `--channel-row-fg-selected` | `var(--color-text-primary)` | — | — |
| `--channel-unread-dot` | 8 px `var(--color-text-primary)` | — | High-contrast dot; unread channel name uses primary + 600 weight |
| `--channel-unread-count-bg` | `var(--color-bg-surface-3)` or `brand-subtle-bg` | — | Count badge `label-sm` tabular |
| `--tab-height` | 40 px desktop / 44 px touch | — | — |
| `--tab-fg` | `var(--color-text-secondary)` | — | — |
| `--tab-fg-active` | `var(--color-text-primary)` | — | — |
| `--tab-indicator` | 2 px `var(--color-brand-indicator)` | — | Underline; selected tab also weight 600 + `aria-selected` |
| `--tab-bg-hover` | `var(--color-bg-hover)` | — | — |
| `--menu-bg` | `var(--color-bg-surface-2)` | — | Portaled dropdown |
| `--menu-border` | `var(--color-border-subtle)` | — | — |
| `--menu-radius` | `var(--radius-lg)` (8 px) | — | — |
| `--menu-shadow` | `var(--shadow-2)` | — | — |
| `--menu-item-height` | 36 px desktop / 44 px touch | — | — |
| `--menu-item-radius` | `var(--radius-md)` (6 px) | — | Inset 4 px |
| `--menu-item-bg-hover` | `var(--color-bg-surface-3)` | — | — |
| `--menu-item-fg` | `var(--color-text-primary)` | — | — |
| `--menu-item-fg-danger` | `var(--color-danger-fg)` | — | Destructive items include icon + text, separated at bottom |

### 12.5 Overlays: Modal, BottomSheet, Toast, Tooltip

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--modal-bg` | `var(--color-bg-surface-2)` | — | Raised from canvas |
| `--modal-border` | `var(--color-border-subtle)` | — | 1 px |
| `--modal-radius` | `var(--radius-xl)` (12 px) | — | — |
| `--modal-shadow` | `var(--shadow-3)` | — | — |
| `--modal-pad` | 24 px | — | 16 px + safe areas on mobile full-screen sheets |
| `--modal-max-w-sm` | 400 px | — | Join dialog, confirms |
| `--modal-max-w-md` | 420 px | — | Profile, auth-like dialogs |
| `--modal-max-w-lg` | 720 px | — | Settings |
| `--modal-max-w-xl` | 760 px | — | Community settings |
| `--sheet-bg` | `var(--color-bg-surface-2)` | — | — |
| `--sheet-radius` | `var(--radius-xl)` top corners only (12 px) | — | Bottom sheet |
| `--sheet-shadow` | `var(--shadow-3)` | — | — |
| `--sheet-handle` | 36×4 px, `var(--color-border-strong)`, radius full | — | Decorative drag affordance |
| `--sheet-max-h` | 80dvh | — | Voice sheet; confirm/action sheets size to content |
| `--sheet-pad-bottom` | `calc(16px + var(--layout-safe-bottom))` | — | Safe-area aware |
| `--toast-bg` | `var(--color-bg-surface-2)` | — | — |
| `--toast-border` | `var(--color-border-subtle)` | — | 1 px |
| `--toast-radius` | `var(--radius-lg)` (8 px) | — | — |
| `--toast-shadow` | `var(--shadow-2)` | — | — |
| `--toast-pad` | 12 px 16 px | — | Min-height 44 px touch |
| `--toast-fg` | `var(--color-text-primary)` | — | — |
| `--toast-accent-danger` | `var(--color-danger-fg)` | — | Leading icon for errors |
| `--toast-accent-success` | `var(--color-success-fg)` | — | Leading icon for success |
| `--tooltip-bg` | `var(--color-bg-tooltip)` | — | Inverse |
| `--tooltip-fg` | `var(--color-text-tooltip)` | — | — |
| `--tooltip-radius` | `var(--radius-sm)` (4 px) | — | — |
| `--tooltip-pad` | 6 px 8 px | — | — |
| `--tooltip-font` | `caption` (12/16, 400) | — | — |
| `--tooltip-shadow` | `var(--shadow-1)` | — | Small pop only; 1 px border optional |

### 12.6 Messages, Composer, Banners, Empty/Error states

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--message-row-pad-x` | 16 px | — | Message area horizontal padding |
| `--message-row-pad-y` | 2 px | — | Consecutive grouped messages; 8 px before a new group |
| `--message-hover-bg` | `rgba(244, 238, 227, 0.04)` | `rgba(41, 32, 25, 0.04)` | Appears on hover and `:focus-within` |
| `--message-author-fg` | `var(--color-text-primary)` | — | Weight 600; no colored usernames |
| `--message-body-fg` | `var(--color-text-primary)` | — | `body-lg` 16/24 |
| `--message-time-fg` | `var(--color-text-muted)` | — | `caption` 12/16 tabular |
| `--message-tombstone-fg` | `var(--color-text-muted)` | — | Italic 16/24, Trash2 16 px muted |
| `--message-highlight-bg` | `var(--color-brand-subtle-bg)` | — | Brief jump-to-message highlight (no flashing) |
| `--message-new-divider` | `var(--color-brand-text)` + 1 px line | — | "New" divider (text + line, not color alone) |
| `--date-divider-line` | `var(--color-border-subtle)` | — | 1 px horizontal rule |
| `--date-divider-fg` | `var(--color-text-muted)` | — | `caption` 600, optional `--color-bg-surface-1` label chip (`radius-sm`) |
| `--typing-fg` | `var(--color-text-muted)` | — | "Alex is typing…" + animated dots (static under reduced motion) |
| `--banner-bg` | `var(--color-warning-bg-subtle)` | — | Offline/reconnecting banner |
| `--banner-fg` | `var(--color-warning-fg)` | — | — |
| `--banner-border` | `var(--color-warning-border)` | — | — |
| `--banner-height` | 40 px min (wraps up to 2 lines mobile) | — | — |
| `--banner-pad-x` | 16 px desktop / 12 px mobile | — | — |
| `--empty-state-icon-bg` | `var(--color-bg-surface-2)` | — | 56–72 px circle with 28–32 px muted/primary icon |
| `--empty-state-title-fg` | `var(--color-text-primary)` | — | `display-sm` (Fraunces) for page empty states; `heading-md` sans for inline variants |
| `--empty-state-body-fg` | `var(--color-text-secondary)` | — | `body-md`, max-width 40ch, centered |
| `--error-state-bg` | `var(--color-danger-bg-subtle)` inline / `var(--color-bg-surface-2)` full-screen | — | Danger subtle for inline error panels |
| `--error-state-fg` | `var(--color-danger-fg)` | — | Paired with TriangleAlert + text |

### 12.7 Voice and calls

| Token | Dark value | Light override | Notes |
|---|---|---|---|
| `--voice-bar-bg` | `var(--color-bg-surface-2)` | — | Elevated docked bar |
| `--voice-bar-border` | `var(--color-border-subtle)` | — | Top border 1 px |
| `--voice-bar-h` | 64 px desktop / 56 px mobile | — | — |
| `--voice-bar-pad-x` | 16 px desktop / 8 px mobile | — | — |
| `--voice-bar-shadow` | `var(--shadow-2)` mobile mini-bar only | — | Desktop bar uses surface step + hairline |
| `--voice-connected-accent` | `var(--color-presence-voice)` (`#F2C15C` / `#85520A`) | — | Tiny live indicator + text "Voice connected" |
| `--voice-tile-bg` | `var(--color-bg-surface-2)` | — | Participant tile resting on content surface-1 |
| `--voice-tile-border` | `var(--color-border-subtle)` | — | 1 px |
| `--voice-tile-radius` | `var(--radius-lg)` (8 px) | — | — |
| `--voice-tile-speaking-ring` | 2–3 px `var(--color-presence-speaking)` (`#EE9EAE` / `#941634`) | — | Static ring under reduced motion; subtle pulse otherwise |
| `--voice-tile-muted-fg` | `var(--color-text-secondary)` with `MicOff` + visible "Muted" | — | Mute icon uses text-secondary, not danger; muted is not an error and must not be mistaken for destructive red |
| `--call-overlay-bg` | `var(--color-stage-bg)` (`#11100D`) | same | Full-viewport stage; stays dark in both themes |
| `--call-card-bg` | `var(--color-stage-surface)` (opaque fallback `#27211B`) | same | Incoming/outgoing/active-voice card on stage |
| `--call-card-border` | `var(--color-stage-border)` | same | 1 px hairline |
| `--call-card-fg` | `var(--color-stage-text)` | same | — |
| `--call-card-fg-secondary` | `var(--color-stage-text-secondary)` | same | — |
| `--call-card-radius` | `var(--radius-xl)` (12 px) desktop / 0 mobile full-bleed | — | — |
| `--call-control-size` | 52 px desktop / 56 px mobile | — | Mute/camera controls; circular controls are allowed here only |
| `--call-end-size` | 52 px desktop / 60 px mobile | — | End call |
| `--call-control-bg` | `#27211B` (`neutral-925`) | same | On stage; circular, 1 px hairline |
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
| `--invite-code-border` | `var(--color-border-strong)` | — | ≥ 3:1 |
| `--invite-code-radius` | `var(--radius-md)` (6 px) | — | — |
| `--invite-code-height` | 48 px | — | — |
| `--danger-zone-bg` | `var(--color-danger-bg-subtle)` | — | Owner-only delete section (single flat tonal block, no nested cards) |
| `--danger-zone-border` | `var(--color-danger-border)` | — | 1 px |
| `--danger-zone-fg` | `var(--color-danger-fg)` | — | — |
| `--danger-zone-radius` | `var(--radius-lg)` (8 px) | — | — |
| `--settings-nav-width` | 184 px desktop; horizontal tabs on mobile | — | — |
| `--settings-row-min-h` | 56 px | — | — |

---

## 13. Implementation checklist (for the frontend `tokens.css` reconciliation)

1. Declare all primitives on `:root` (theme-independent).
2. Declare semantic tokens for dark on `:root, [data-theme="dark"]`; declare light overrides under `[data-theme="light"]`.
3. Declare component tokens in the same theme scopes; light overrides only where listed or where a semantic alias automatically resolves.
4. Add `@font-face` for bundled Fraunces (`fraunces-latin-full-normal.woff2`, `font-weight: 100 900`, `font-display: swap`) and ship `OFL.txt`; no external font/CDN requests. Do not bundle Inter/Space Grotesk/Poppins/Montserrat.
5. Expose breakpoints as constants used in `@media` conditions (reuse exact values from §9; custom properties do not work inside media queries).
6. Add global helpers: `.visually-hidden` (clip-path pattern) and a `:focus-visible` default using `--focus-ring` with `--focus-ring-offset`.
7. Add a `prefers-reduced-motion: reduce` query that zeroes non-essential transitions/animations and disables transforms/pulses; verify the speaking ring becomes static and sheets appear without sliding.
8. Use `font-variant-numeric: tabular-nums` for timestamps, call durations, counters, and invite codes; fall back to `--font-mono` if a platform font cannot supply tabular figures.
9. Ban raw hex values outside the token file; add a lint/check once the frontend has a CSS layer. Do not allow cool-tinted neutrals, gradient text/buttons, or decorative glow/shadows into component CSS.
10. Re-run contrast verification in CI if any token changes: key text pairs ≥ 4.5:1, UI boundaries/focus/presence ≥ 3:1, both themes. §2.5 is the baseline. Also check the destructive tonal treatments still include an icon and explicit verb.
11. Phase 0 shell (`apps/desktop`) should use `--color-bg-canvas`, `--color-text-primary`, `--color-text-secondary`, `--color-brand-text`, `--font-display` (wordmark), `--font-ui`, and the semantic status tokens for the `GET /healthz` indicator; no ad-hoc palette values.
