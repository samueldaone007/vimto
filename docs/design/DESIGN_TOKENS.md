# Vimto Design Tokens — Modern Cordial

**Status:** Phase 0/1 design baseline — visual direction replaced with the owner-approved **Vimto — Modern Cordial** system from the Stitch/Google Stitch export (`vimto_design_system.md` + desktop/mobile `code.html` screens, December 2026). The frontend `apps/desktop` implements the same export concurrently; this file is the authoritative CSS-variable-ready token map.  
**Direction:** Calm, editorial modern dark-first workspace: Radix Sand/Charcoal neutrals, one carmine accent (`#C82838`), Instrument Sans for all type (display, UI and the `Vimto` wordmark), JetBrains Mono for metadata, and the owner-picked **Concept A “Meet” V** logo mark. Full concept, logo geometry, voice and guardrails: [`BRAND.md`](./BRAND.md).  
**Theme policy:** **Dark-first.** `:root, [data-theme="dark"]` carries the export's dark palette; `[data-theme="light"]` carries the complete export light mapping.  
**Authority:** Hex values, variable names, roles, type, radii, motion and z-index are normative. No retired identity tokens or font families remain.  
**Related:** `docs/design/BRAND.md`, `docs/design/UX_SPEC.md`, `docs/design/COMPONENTS.md`, `docs/design/WIREFRAMES.md`.

---

## 0. Visual direction & anti-slop guardrails

### 0.1 Direction summary

**Vimto — Modern Cordial.** A quiet, editorial-grade community workspace: one 256 px sidebar (community switcher, plain channel rows, On Air card, user row), a generous centered reading column (`max-width: 768px` chat / `896px` Friends), tonal Radix-style surface stepping instead of drop shadows, 1 px hairlines, carmine used only as a decisive accent, and three typefaces with strict jobs. The reference mood is Linear / Are.na / Cosmos restraint — not Discord's multi-rail, member-column silhouette.

1. **Flat tonal stepping, not elevation.** Hierarchy comes from `#111110` canvas → `#191918` sidebar/cards → `#1E1E1C` containers → `#262624` high → `#31312E` highest, separated by 1 px `outline-variant` hairlines. No box-shadow elevation, no glass, no glow, no gradients.
2. **Carmine is one confident ink.** `#C82838` fills primary actions and brand moments with white text (5.50:1). On dark, `#C82838` is **fill-only** (3.43:1 against canvas — acceptable for a non-text boundary, not for body text); the dark text/icon accent is `#FFB3B1` (11.10:1). Light-theme primary is `#A50423` (white 7.95:1) with `#C82838` available for brand marks.
3. **Two typefaces, strict jobs.** **Instrument Sans** sets everything typographic that is not metadata: display/auth headlines, the `Vimto` wordmark (`800`, tracking `-0.03em`), channel and section titles, message bodies, buttons, inputs and labels. **JetBrains Mono** sets timestamps, `@username` handles, counts, invite codes and keyboard hints only. No serif/display face is bundled or referenced.
4. **Calm structure, plain words.** One sidebar, no server icon rail, no permanent right member column, no all-caps channel headers, no decorative numbering (`01 # general` is forbidden; channels are simply `general`, `match-clips`, `patch-notes`, `lounge`). Labels are action-oriented: `Add Friend`, `Join Lounge`, `Send`, `Sign In`.
5. **Quiet state, never colour alone.** Presence = dot/icon + text; speaking = ring + `Speaking` label; muted = icon + `Muted`; errors = icon + message + `aria-invalid`.

### 0.2 Source export & free resources

| Resource | Licence | Use in Vimto |
|---|---|---|
| **Instrument Sans** (Google Fonts) | SIL Open Font License 1.1 | All type roles: display/auth headlines, `Vimto` wordmark (weight 800), UI, messages, labels, buttons, inputs. Self-hosted woff2 (weights 400/500/600/700/800), `font-display: swap`. |
| **JetBrains Mono** (Google Fonts) | SIL Open Font License 1.1 | Timestamps (`18:04`), `@username` handles, counts, invite codes, `⌘K` hints. Self-hosted woff2, `font-display: swap`. |
| **Radix Colors** (MIT) | MIT | Source of the Sand/Charcoal dark scale, Oat/Stone light scale and carmine-red relationships used by the export. |
| **Lucide** (ISC) | ISC | Inline SVG icons, 1.75 px stroke, round caps/joins. Do not load Material Symbols or icon fonts. |
| **Stitch export** (`stitch_v_mto_design_system_shell/`) | Owner-supplied | Source of truth for palette, type scale, radii, motion and the `auth`, `workspace_chat`, `friends`, `voice_call` desktop/mobile structures. |
| Inspiration sites | Reference only | Linear, Are.na, Cosmos for calm editorial density; Letterboxd for restrained metadata. No colours, layouts or trade dress copied. |

### 0.3 Do / Don't guardrails

**Do**

- Start in grayscale: surface stepping, hairlines, spacing and weight must carry hierarchy before carmine is added.
- Keep carmine for the primary action per region (`Sign In`, `Create Account`, `Send`, `Add Friend`, `Join Lounge`, `Join`, `Leave`, `End Call`), the active channel/filter dot, unread dot and the right stroke of the Meet V mark.
- Use `#FFB3B1` (dark) / `#A50423` (light) whenever brand colour is **text or a small icon** on a surface.
- Use flat containers at 8–12 px radius (16 px for auth/modal containers) with 1 px `outline-variant` hairlines; put form controls on `surface-lowest` with a 3:1 border (`--color-outline`).
- Use the **Meet V** mark (rounded tile + two meeting strokes) and the Instrument Sans 800 `Vimto` wordmark per §3.3; Instrument Sans for all type, JetBrains Mono only for metadata.
- Pair every status colour with text or an icon + label; keep touch targets ≥44 px on Android; honour `prefers-reduced-motion`.

**Don't**

- No purple/blue synthetic gradients, glassmorphism, glow, soft colored shadows, gradient text, noise/grain textures or background blobs.
- No serif + cream + terracotta "tasteful template"; no serif display fonts at all; no decorative numbered overlines, ledger indices, stamps, seals, droplet/measure motifs, ribbons, rotated stickers or faux print shadows.
- No Discord-style server icon rail, no permanent right member column, no all-caps channel group headers, no role-coloured usernames.
- No pill-shaped buttons or inputs (full radius is only for avatars, status dots/pills/count badges, segmented tab track items and circular call controls).
- No emoji icons, no icon fonts, no Material Symbols; only Lucide 1.75 px inline strokes.
- No secondary accent hue competing with carmine; success green, warning amber, error salmon/red and teal info are status-only.
- No `#C82838` body text on dark surfaces; no white text on `#FFB3B1`; no reliance on hue alone.

---

## 1. Token architecture & conventions

| Tier | Purpose | Naming | Example |
|---|---|---|---|
| **1. Primitive** | Raw palette steps from the export + accessible status text grades. | `--primitive-{family}-{step}` | `--primitive-carmine-500: #C82838` |
| **2. Semantic** | Theme-dependent roles (dark on `:root`, light in `[data-theme="light"]`). | `--color-*`, `--radius-*`, `--space-*`, `--type-*`, `--duration-*` | `--color-surface-low` |
| **3. Component** | Optional per-component decisions. | `--{component}-{part}-{state}` | `--button-primary-bg` |

Rules:
- Components consume semantic or component tokens; raw hex appears only in the token declarations.
- Theme switching happens only at the semantic layer. Structure, spacing, radii and motion are theme-independent.
- Text colours are opaque; translucent scrims are reserved for modal/call overlays.
- Contrast ratios below use the WCAG 2.x relative-luminance formula, rounded to two decimals. AA: ≥4.50:1 normal text, ≥3.00:1 large text and non-text UI boundaries/focus/presence.

---

## 2. Colour

### 2.1 Primitive palettes

**Dark Sand/Charcoal neutrals** (export dark + inverse tokens):

| Token | Hex | Role |
|---|---|---|
| `--primitive-ink-0` | `#111110` | Canvas, lowest surface, dim surface |
| `--primitive-ink-1` | `#191918` | Sidebar/card low surface, inverse on-surface |
| `--primitive-ink-2` | `#1E1E1C` | Container |
| `--primitive-ink-3` | `#262624` | Container high |
| `--primitive-ink-4` | `#2A2A28` | Surface variant / secondary container |
| `--primitive-ink-5` | `#2E2E2B` | Outline variant (hairline) |
| `--primitive-ink-6` | `#31312E` | Container highest / surface bright |
| `--primitive-ink-7` | `#7C7B74` | Outline (strong boundary) |
| `--primitive-ink-8` | `#B5B3AD` | On-surface variant / secondary |
| `--primitive-ink-9` | `#EEEEEC` | On-surface / inverse surface |

**Light Oat/Stone neutrals** (export light tokens):

| Token | Hex | Role |
|---|---|---|
| `--primitive-paper-0` | `#FFFFFF` | Surface bright / container lowest |
| `--primitive-paper-1` | `#FDFDFC` | Background / surface |
| `--primitive-paper-2` | `#F9F9F8` | Container low / inverse on-surface |
| `--primitive-paper-3` | `#F1F0EF` | Container |
| `--primitive-paper-4` | `#E9E8E6` | Container high / secondary container / surface variant |
| `--primitive-paper-5` | `#E2E1DE` | Container highest / surface dim |
| `--primitive-paper-6` | `#CFCECA` | Outline variant (hairline) |
| `--primitive-paper-7` | `#8D8D86` | Outline (strong boundary) |
| `--primitive-paper-8` | `#63635E` | On-surface variant / secondary |
| `--primitive-paper-9` | `#21201C` | On-surface / inverse surface / secondary container text |

**Cordial Carmine scale** (export primary family + derived hover/active steps):

| Token | Hex | Role |
|---|---|---|
| `--primitive-carmine-100` | `#FFE3E2` | On-primary-container (light & dark), soft tint |
| `--primitive-carmine-200` | `#FFB3B1` | Dark primary accent text/icon, light inverse primary |
| `--primitive-carmine-450` | `#E5484D` | **Meet V logo mark right stroke on dark** (bright carmine-on-dark, 4.27:1 on the dark tile) |
| `--primitive-carmine-500` | `#C82838` | Brand / dark primary fill / light primary container / Meet V right stroke on light |
| `--primitive-paper-line` | `#D8D6D0` | **Meet V light-tile hairline stroke** (light theme logo tile only) |
| `--primitive-carmine-600` | `#B91B2F` | Dark primary hover, dark inverse primary |
| `--primitive-carmine-700` | `#A50423` | Light primary fill, dark primary active |
| `--primitive-carmine-800` | `#93000A` | Light primary hover |
| `--primitive-carmine-900` | `#680012` | Dark on-primary, light primary active |

**Status primitives** (export success/warning/error/tertiary + contrast-verified text grades):

| Token | Hex | Role |
|---|---|---|
| `--primitive-green-500` | `#30A46C` | Success fill / online dot (dark), speaking ring |
| `--primitive-green-300` | `#3DD68C` | Dark success **text/icon** grade (passes on every dark surface) |
| `--primitive-green-600` | `#146C43` | Light success **text/icon** & online-dot grade (passes on every light surface) |
| `--primitive-amber-500` | `#E5A000` | Warning fill / dark warning text (passes on dark surfaces) |
| `--primitive-amber-700` | `#8A5A00` | Light warning text grade |
| `--primitive-red-100` | `#FFDAD6` | Light error container / dark on-error-container |
| `--primitive-red-300` | `#FFB4AB` | Dark error text/icon |
| `--primitive-red-600` | `#BA1A1A` | Light error fill/text |
| `--primitive-red-800` | `#93000A` | Dark error container / light on-error-container |
| `--primitive-red-900` | `#690005` | Dark on-error |
| `--primitive-teal-100` | `#AAF7FF` | On-tertiary-container (both themes) |
| `--primitive-teal-300` | `#7DD4DD` | Dark tertiary/info text/icon |
| `--primitive-teal-600` | `#005B61` | Light tertiary/info text |
| `--primitive-teal-700` | `#00757D` | Tertiary container (both themes) |
| `--primitive-teal-900` | `#00363B` | Dark on-tertiary |

### 2.2 Semantic colour tokens — dark default (`:root, [data-theme="dark"]`)

| Token | Dark value | Light override `[data-theme="light"]` | Use |
|---|---|---|---|
| `--color-bg` | `#111110` (`ink-0`) | `#FDFDFC` (`paper-1`) | App canvas / page background |
| `--color-surface-lowest` | `#111110` | `#FFFFFF` | Inputs, call stage, lowest well |
| `--color-surface-low` | `#191918` | `#F9F9F8` | Sidebar, cards, composer, menu panels |
| `--color-surface` | `#1E1E1C` | `#F1F0EF` | Main canvas / segmented track / hover well |
| `--color-surface-high` | `#262624` | `#E9E8E6` | High cards, secondary buttons, active rows |
| `--color-surface-highest` | `#31312E` | `#E2E1DE` | Selected rows, avatars, active tab, badges |
| `--color-surface-variant` | `#2A2A28` | `#E9E8E6` | Secondary container / pressed surface |
| `--color-surface-bright` | `#31312E` | `#FFFFFF` | Elevated bright surface |
| `--color-surface-dim` | `#111110` | `#E2E1DE` | Dimmed background |
| `--color-surface-inverse` | `#EEEEEC` | `#21201C` | Inverse surfaces (tooltips, inverse chips) |
| `--color-on-inverse` | `#191918` | `#F9F9F8` | Text on inverse surface |
| `--color-on-surface` | `#EEEEEC` | `#21201C` | Primary text and icons |
| `--color-on-surface-variant` | `#B5B3AD` | `#63635E` | Secondary text, muted metadata, placeholders |
| `--color-text-disabled` | `#7C7B74` | `#8D8D86` | Disabled labels (non-essential; exempt from AA) |
| `--color-outline` | `#7C7B74` | `#8D8D86` | Strong boundary / 3:1 control border |
| `--color-outline-variant` | `#2E2E2B` | `#CFCECA` | Decorative hairline / card divider only |
| `--color-border-subtle` | `var(--color-outline-variant)` | same | Hairline dividers, card outlines |
| `--color-border-control` | `var(--color-outline)` | same | **Accessibility override:** input borders, checkbox/radio bounds (3:1+); export's `outline-variant` on controls is not used as the sole boundary |
| `--color-focus-ring` | `#FFB3B1` (`carmine-200`) | `#A50423` (`carmine-700`) | Visible focus indicator (2 px + 2 px offset) |
| `--color-primary` | `#C82838` (`carmine-500`) | `#A50423` (`carmine-700`) | Primary button fill |
| `--color-primary-hover` | `#B91B2F` (`carmine-600`) | `#93000A` (`carmine-800`) | Primary hover fill |
| `--color-primary-active` | `#A50423` (`carmine-700`) | `#680012` (`carmine-900`) | Primary active fill |
| `--color-on-primary` | `#FFFFFF` | `#FFFFFF` | Text/icon on primary fill |
| `--color-primary-container` | `#C82838` (`carmine-500`) | `#C82838` | Brand container fill for accent tiles/count badges and inverse-context highlights |
| `--color-on-primary-container` | `#FFE3E2` | `#FFE3E2` | Text on primary container (4.54:1) |
| `--color-accent` | `#FFB3B1` (`carmine-200`) | `#A50423` (`carmine-700`) | Brand-coloured text, links, inline action labels, icons |
| `--color-on-accent` | `#680012` | `#FFFFFF` | Text on an accent-filled chip (7.72:1 dark / 7.95:1 light) |
| `--color-brand` | `#C82838` | `#C82838` | Active/unread dots, brand accents (fill-only on dark; logo mark uses §3.3 tokens) |
| `--color-success` | `#30A46C` | `#30A46C` | Success icon/dot fill, speaking ring base |
| `--color-on-success` | `#111110` | `#111110` | Text/icon on success fill |
| `--color-success-text` | `#3DD68C` | `#146C43` | Success text/icon on surfaces (AA on every surface) |
| `--color-warning` | `#E5A000` | `#E5A000` | Warning icon/dot fill |
| `--color-on-warning` | `#111110` | `#111110` | Text on warning fill |
| `--color-warning-text` | `#E5A000` | `#8A5A00` | Warning text/icon on surfaces |
| `--color-error` | `#FFB4AB` | `#BA1A1A` | Error text/icon, invalid field text |
| `--color-on-error` | `#690005` | `#FFFFFF` | Text on error fill |
| `--color-error-container` | `#93000A` | `#FFDAD6` | Error tonal surface / danger fill base |
| `--color-on-error-container` | `#FFDAD6` | `#93000A` | Text on error container (7.24:1 both) |
| `--color-info` | `#7DD4DD` | `#005B61` | Info text/icon |
| `--color-on-info` | `#00363B` | `#FFFFFF` | Text on info fill |
| `--color-info-container` | `#00757D` | `#00757D` | Info banner/pill container |
| `--color-on-info-container` | `#AAF7FF` | `#AAF7FF` | Text on info container (4.55:1) |
| `--color-scrim` | `rgba(0, 0, 0, 0.64)` | `rgba(33, 32, 28, 0.36)` | Modal/sheet/menu backdrop |
| `--color-stage-bg` | `#111110` | `#111110` | Full-bleed call stage (dark in both themes) |
| `--color-stage-surface` | `#191918` | `#191918` | Call cards/header/footer on stage |
| `--color-stage-border` | `#2E2E2B` | `#2E2E2B` | Hairlines on stage |
| `--color-stage-text` | `#EEEEEC` | `#EEEEEC` | Text on stage |
| `--color-stage-text-variant` | `#B5B3AD` | `#B5B3AD` | Secondary text on stage |
| `--color-presence-online` | `#30A46C` | `#146C43` | Online dot |
| `--color-presence-offline` | `var(--color-outline)` | same | Offline ring |
| `--color-presence-voice` | `#E5A000` | `#8A5A00` | In-voice glyph |
| `--color-presence-call` | `#7DD4DD` | `#005B61` | In-call glyph |
| `--color-presence-cutout` | `var(--color-surface)` | same | 2 px cutout ring around avatar dots (override per container) |

**Colour notes**

- **`#C82838` on dark is fill-only.** It reaches 3.43:1 against `#111110` (passes ≥3:1 for a filled control/indicator boundary) but fails 4.5:1 for text and drops to 2.37:1 on `#31312E`. Never use carmine as body text on dark; use `--color-accent` (`#FFB3B1`, 11.10:1 / 7.66:1 on highest).
- **White on primary:** `#FFFFFF` on `#C82838` = **5.50:1**; on `#B91B2F` hover = **6.44:1**; on `#A50423` = **7.95:1**; on `#93000A` = **9.35:1**. Primary buttons meet AA in both themes.
- **Status text grades:** export `#30A46C` on light `#F1F0EF` is 2.77:1 and `#E5A000` on light `#FDFDFC` is 2.20:1 — sufficient as decorative fills only. Text/icon uses `--color-success-text` (`#146C43` light, 6.34:1 on canvas; 4.93:1 on highest) and `--color-warning-text` (`#8A5A00` light, 5.82:1 on canvas; 4.53:1 on highest). Dark uses `#3DD68C` (10.07:1 canvas) and `#E5A000` (8.42:1 canvas; 5.82:1 on highest).
- **Focus:** dark focus ring `#FFB3B1` (11.10:1 on canvas; 7.66:1 on highest) instead of `#C82838` so the ring stays ≥3:1 even on `surface-highest`; light focus ring `#A50423` (7.81:1). Export's carmine hairline focus is kept as the field border highlight (`border-color: var(--color-accent)`), with the 2 px ring as the accessible indicator.
- **Control boundaries:** export `outline-variant` hairlines (`#2E2E2B` dark = 1.39:1, `#CFCECA` light = 1.55:1) are decorative. Inputs and checkable controls use `--color-border-control` (`#7C7B74` dark: 4.45:1 on lowest, 3.07:1 on highest; `#8D8D86` light: 3.34:1 on white, 3.17:1 on `surface-low`).

### 2.3 Contrast verification — measured WCAG ratios (both themes)

| Pair | Foreground | Background | Ratio | Requirement | Result |
|---|---|---|---|---|---|
| Dark text primary on canvas | `#EEEEEC` | `#111110` | 16.26:1 | ≥ 4.5 text | Pass |
| Dark text primary on surface-low | `#EEEEEC` | `#191918` | 15.14:1 | ≥ 4.5 text | Pass |
| Dark text primary on container | `#EEEEEC` | `#1E1E1C` | 14.37:1 | ≥ 4.5 text | Pass |
| Dark text primary on surface-high | `#EEEEEC` | `#262624` | 13.05:1 | ≥ 4.5 text | Pass |
| Dark text primary on surface-highest | `#EEEEEC` | `#31312E` | 11.23:1 | ≥ 4.5 text | Pass |
| Dark text primary on surface-variant | `#EEEEEC` | `#2A2A28` | 12.38:1 | ≥ 4.5 text | Pass |
| Dark secondary text on canvas | `#B5B3AD` | `#111110` | 9.01:1 | ≥ 4.5 text | Pass |
| Dark secondary text on surface-low | `#B5B3AD` | `#191918` | 8.39:1 | ≥ 4.5 text | Pass |
| Dark secondary text on container | `#B5B3AD` | `#1E1E1C` | 7.96:1 | ≥ 4.5 text | Pass |
| Dark secondary text on surface-high | `#B5B3AD` | `#262624` | 7.23:1 | ≥ 4.5 text | Pass |
| Dark secondary text on surface-highest | `#B5B3AD` | `#31312E` | 6.22:1 | ≥ 4.5 text | Pass |
| Dark primary button text | `#FFFFFF` | `#C82838` | 5.50:1 | ≥ 4.5 text | Pass |
| Dark primary hover text | `#FFFFFF` | `#B91B2F` | 6.44:1 | ≥ 4.5 text | Pass |
| Dark primary active text | `#FFFFFF` | `#A50423` | 7.95:1 | ≥ 4.5 text | Pass |
| Dark on-primary-container | `#FFE3E2` | `#C82838` | 4.54:1 | ≥ 4.5 text | Pass |
| Dark accent text on canvas | `#FFB3B1` | `#111110` | 11.10:1 | ≥ 4.5 text | Pass |
| Dark accent text on surface-low | `#FFB3B1` | `#191918` | 10.33:1 | ≥ 4.5 text | Pass |
| Dark accent text on surface-high | `#FFB3B1` | `#262624` | 8.91:1 | ≥ 4.5 text | Pass |
| Dark accent text on surface-highest | `#FFB3B1` | `#31312E` | 7.66:1 | ≥ 4.5 text | Pass |
| Dark text on accent chip | `#680012` | `#FFB3B1` | 7.72:1 | ≥ 4.5 text | Pass |
| Dark carmine fill boundary on canvas | `#C82838` | `#111110` | 3.43:1 | ≥ 3.0 UI boundary (non-text only) | Pass as fill |
| Dark carmine fill boundary on surface-low | `#C82838` | `#191918` | 3.20:1 | ≥ 3.0 UI boundary (non-text only) | Pass as fill |
| Dark carmine on surface-highest | `#C82838` | `#31312E` | 2.37:1 | ≥ 3.0 UI boundary | Fail — fill-only; never use here or as text |
| Dark success text on canvas | `#3DD68C` | `#111110` | 10.07:1 | ≥ 4.5 text | Pass |
| Dark success text on surface-highest | `#3DD68C` | `#31312E` | 6.96:1 | ≥ 4.5 text | Pass |
| Dark on-success text | `#111110` | `#30A46C` | 5.99:1 | ≥ 4.5 text | Pass |
| Dark success dot (export fill) on surface-highest | `#30A46C` | `#31312E` | 4.13:1 | ≥ 3.0 non-text | Pass |
| Dark warning text on canvas | `#E5A000` | `#111110` | 8.42:1 | ≥ 4.5 text | Pass |
| Dark warning text on surface-highest | `#E5A000` | `#31312E` | 5.82:1 | ≥ 4.5 text | Pass |
| Dark error text on canvas | `#FFB4AB` | `#111110` | 11.13:1 | ≥ 4.5 text | Pass |
| Dark error text on surface-high | `#FFB4AB` | `#262624` | 8.93:1 | ≥ 4.5 text | Pass |
| Dark error text on surface-highest | `#FFB4AB` | `#31312E` | 7.69:1 | ≥ 4.5 text | Pass |
| Dark on-error-container | `#FFDAD6` | `#93000A` | 7.24:1 | ≥ 4.5 text | Pass |
| Dark danger solid text | `#FFDAD6` | `#93000A` | 7.24:1 | ≥ 4.5 text | Pass |
| Dark error container text on error fill | `#690005` | `#FFB4AB` | 7.72:1 | ≥ 4.5 text | Pass |
| Dark info text on canvas | `#7DD4DD` | `#111110` | 11.10:1 | ≥ 4.5 text | Pass |
| Dark info text on surface-highest | `#7DD4DD` | `#31312E` | 7.66:1 | ≥ 4.5 text | Pass |
| Dark on-info-container | `#AAF7FF` | `#00757D` | 4.55:1 | ≥ 4.5 text | Pass |
| Dark strong outline on canvas | `#7C7B74` | `#111110` | 4.45:1 | ≥ 3.0 UI boundary | Pass |
| Dark strong outline on surface-highest | `#7C7B74` | `#31312E` | 3.07:1 | ≥ 3.0 UI boundary | Pass |
| Dark outline-variant hairline on canvas | `#2E2E2B` | `#111110` | 1.39:1 | Decorative only | Not a control boundary |
| Dark focus ring on canvas | `#FFB3B1` | `#111110` | 11.10:1 | ≥ 3.0 non-text | Pass |
| Dark focus ring on surface-highest | `#FFB3B1` | `#31312E` | 7.66:1 | ≥ 3.0 non-text | Pass |
| Light text primary on canvas | `#21201C` | `#FDFDFC` | 16.02:1 | ≥ 4.5 text | Pass |
| Light text primary on surface-low | `#21201C` | `#F9F9F8` | 15.48:1 | ≥ 4.5 text | Pass |
| Light text primary on container | `#21201C` | `#F1F0EF` | 14.32:1 | ≥ 4.5 text | Pass |
| Light text primary on surface-high | `#21201C` | `#E9E8E6` | 13.31:1 | ≥ 4.5 text | Pass |
| Light text primary on surface-highest | `#21201C` | `#E2E1DE` | 12.47:1 | ≥ 4.5 text | Pass |
| Light secondary text on canvas | `#63635E` | `#FDFDFC` | 5.93:1 | ≥ 4.5 text | Pass |
| Light secondary text on surface-low | `#63635E` | `#F9F9F8` | 5.73:1 | ≥ 4.5 text | Pass |
| Light secondary text on container | `#63635E` | `#F1F0EF` | 5.31:1 | ≥ 4.5 text | Pass |
| Light secondary text on surface-high | `#63635E` | `#E9E8E6` | 4.93:1 | ≥ 4.5 text | Pass |
| Light secondary text on surface-highest | `#63635E` | `#E2E1DE` | 4.62:1 | ≥ 4.5 text | Pass |
| Light primary button text | `#FFFFFF` | `#A50423` | 7.95:1 | ≥ 4.5 text | Pass |
| Light primary hover text | `#FFFFFF` | `#93000A` | 9.35:1 | ≥ 4.5 text | Pass |
| Light primary active text | `#FFFFFF` | `#680012` | 13.15:1 | ≥ 4.5 text | Pass |
| Light brand solid text | `#FFFFFF` | `#C82838` | 5.50:1 | ≥ 4.5 text | Pass |
| Light on-primary-container | `#FFE3E2` | `#C82838` | 4.54:1 | ≥ 4.5 text | Pass |
| Light accent text on canvas | `#A50423` | `#FDFDFC` | 7.81:1 | ≥ 4.5 text | Pass |
| Light accent text on surface-low | `#A50423` | `#F9F9F8` | 7.55:1 | ≥ 4.5 text | Pass |
| Light accent text on container | `#A50423` | `#F1F0EF` | 6.98:1 | ≥ 4.5 text | Pass |
| Light accent text on surface-highest | `#A50423` | `#E2E1DE` | 6.08:1 | ≥ 4.5 text | Pass |
| Light carmine brand mark on canvas | `#C82838` | `#FDFDFC` | 5.41:1 | ≥ 4.5 text / ≥ 3 non-text | Pass |
| Light success text on canvas | `#146C43` | `#FDFDFC` | 6.34:1 | ≥ 4.5 text | Pass |
| Light success text on container | `#146C43` | `#F1F0EF` | 5.67:1 | ≥ 4.5 text | Pass |
| Light success text on surface-highest | `#146C43` | `#E2E1DE` | 4.93:1 | ≥ 4.5 text | Pass |
| Light success fill as text on canvas (export fill) | `#30A46C` | `#FDFDFC` | 3.10:1 | ≥ 4.5 text | Fail — fill/dot only; use `--color-success-text` |
| Light on-success | `#111110` | `#30A46C` | 5.99:1 | ≥ 4.5 text | Pass |
| Light warning text on canvas | `#8A5A00` | `#FDFDFC` | 5.82:1 | ≥ 4.5 text | Pass |
| Light warning text on surface-highest | `#8A5A00` | `#E2E1DE` | 4.53:1 | ≥ 4.5 text | Pass |
| Light warning fill as text on canvas (export fill) | `#E5A000` | `#FDFDFC` | 2.20:1 | ≥ 4.5 text | Fail — fill/icon only; use `--color-warning-text` |
| Light error text on canvas | `#BA1A1A` | `#FDFDFC` | 6.35:1 | ≥ 4.5 text | Pass |
| Light error text on container | `#BA1A1A` | `#F1F0EF` | 5.68:1 | ≥ 4.5 text | Pass |
| Light danger solid text | `#FFFFFF` | `#BA1A1A` | 6.46:1 | ≥ 4.5 text | Pass |
| Light on-error-container | `#93000A` | `#FFDAD6` | 7.24:1 | ≥ 4.5 text | Pass |
| Light on-error (export fill) | `#FFFFFF` | `#BA1A1A` | 6.46:1 | ≥ 4.5 text | Pass |
| Light info text on canvas | `#005B61` | `#FDFDFC` | 7.73:1 | ≥ 4.5 text | Pass |
| Light info text on container | `#005B61` | `#F1F0EF` | 6.91:1 | ≥ 4.5 text | Pass |
| Light on-info-container | `#AAF7FF` | `#00757D` | 4.55:1 | ≥ 4.5 text | Pass |
| Light strong outline on white | `#8D8D86` | `#FFFFFF` | 3.34:1 | ≥ 3.0 UI boundary | Pass |
| Light strong outline on surface-low | `#8D8D86` | `#F9F9F8` | 3.17:1 | ≥ 3.0 UI boundary | Pass |
| Light outline-variant hairline on canvas | `#CFCECA` | `#FDFDFC` | 1.55:1 | Decorative only | Not a control boundary |
| Light focus ring on canvas | `#A50423` | `#FDFDFC` | 7.81:1 | ≥ 3.0 non-text | Pass |
| Light focus ring on highest | `#A50423` | `#E2E1DE` | 6.08:1 | ≥ 3.0 non-text | Pass |
| Dark Meet V left stroke on tile | `#EEEEEC` | `#1E1E1C` | 14.37:1 | ≥ 3.0 non-text | Pass |
| Dark Meet V right stroke on tile | `#E5484D` | `#1E1E1C` | 4.27:1 | ≥ 3.0 non-text | Pass |
| Light Meet V left stroke on tile | `#111110` | `#EEEEEC` | 16.26:1 | ≥ 3.0 non-text | Pass |
| Light Meet V right stroke on tile | `#C82838` | `#EEEEEC` | 4.74:1 | ≥ 3.0 non-text | Pass |

---

## 3. Typography & brand logo

### 3.1 Families & loading

| Token | Value | Licence / source | Job |
|---|---|---|---|
| `--font-ui` | `"Instrument Sans", "Segoe UI Variable Text", "Roboto", system-ui, sans-serif` | SIL OFL 1.1, Google Fonts; self-hosted woff2 (400–800), `font-display: swap` | **All typography:** display/auth headlines, `Vimto` wordmark (800), navigation, channels, messages, buttons, fields, labels |
| `--font-mono` | `"JetBrains Mono", "Cascadia Mono", "Roboto Mono", ui-monospace, monospace` | SIL OFL 1.1, Google Fonts; self-hosted woff2 (500), `font-display: swap` | Metadata only: timestamps `18:04`, `@username`, counts, invite codes, `⌘K` hints, call durations |

- **Two local webfont families only; no serif/display face.** The previous display serif is removed and must not be referenced or bundled. Ship Instrument Sans (400/600/700/800 or its variable file) + JetBrains Mono 500 and their OFL texts. No network font requests at runtime.
- No Material Symbols / Google Material Icons web font; icons are inline Lucide SVGs.
- Letter-spacing values are explicit per role; do not inherit browser defaults.

### 3.2 Type roles

| Role token | Family | Size / line | Weight | Tracking | Use |
|---|---|---|---|---|---|
| `--type-display` | Instrument Sans | 36 / 42 px | 700 | −0.5 px | Auth desktop editorial headline; largest page displays |
| `--type-display-sm` | Instrument Sans | 28 / 34 px | 700 | −0.25 px | Auth mobile headline, large empty/error display |
| `--type-headline` | Instrument Sans | 24 / 30 px | 700 | −0.25 px | Editorial/auth/empty-state headlines, large dialog headings |
| `--type-title-lg` | Instrument Sans | 18 / 24 px | 600 | −0.2 px | Content header titles (`general`, `Online`, `Friends`), modal titles |
| `--type-title-md` | Instrument Sans | 15 / 20 px | 600 | −0.1 px | Community switcher name, channel header mobile title, message author, friend name, participant name, card titles |
| `--type-body` | Instrument Sans | 15 / 22 px | 400 | 0 | Message body, input text, primary descriptions |
| `--type-body-sm` | Instrument Sans | 13 / 18 px | 400 | 0 | Topics, helpers, presence text, secondary descriptions, compact links |
| `--type-label` | Instrument Sans | 14 / 20 px | 600 | 0 | Buttons, field labels, active channel rows, segmented tabs |
| `--type-label-sm` | Instrument Sans | 12 / 16 px | 600 | +0.4 px | Compact buttons, count/status pills, avatar initials, `HD Video` pill |
| `--type-mono` | JetBrains Mono | 12 / 16 px | 500 | 0 (`tabular-nums`) | Timestamps `18:04`, `@username`, counts, invite codes, `⌘K` hints, call durations |
| `--type-wordmark` | Instrument Sans | 800 weight; size by context (`--wordmark-size-*`) | 800 | −0.03em | `Vimto` wordmark only |

**Implementation tokens (font shorthand + tracking):**

```css
--type-display: 700 36px/42px var(--font-ui);
--type-display-tracking: -0.5px;
--type-display-sm: 700 28px/34px var(--font-ui);
--type-display-sm-tracking: -0.25px;
--type-headline: 700 24px/30px var(--font-ui);
--type-headline-tracking: -0.25px;
--type-title-lg: 600 18px/24px var(--font-ui);
--type-title-lg-tracking: -0.2px;
--type-title-md: 600 15px/20px var(--font-ui);
--type-title-md-tracking: -0.1px;
--type-body: 400 15px/22px var(--font-ui);
--type-body-tracking: 0px;
--type-body-sm: 400 13px/18px var(--font-ui);
--type-body-sm-tracking: 0px;
--type-label: 600 14px/20px var(--font-ui);
--type-label-tracking: 0px;
--type-label-sm: 600 12px/16px var(--font-ui);
--type-label-sm-tracking: 0.4px;
--type-mono: 500 12px/16px var(--font-mono);
--type-mono-tracking: 0px;
--type-wordmark: 800 normal var(--font-ui);
--type-wordmark-tracking: -0.03em;
```

**Typography rules:** Instrument Sans sets every word, including the wordmark and display headlines; never introduce a serif or third family. JetBrains Mono is never used for sentences; apply `font-variant-numeric: tabular-nums` to timers, counts and timestamps. Under Android font scaling, spacing wraps rather than clipping at 200%; Android inputs use ≥16 px text (`body` overridden to 16 px via `--input-font-mobile`).

### 3.3 Brand logo — Concept A “Meet” V (owner-picked)

The wordmark and mark are one identity: **Instrument Sans 800 `Vimto`** beside a rounded-square tile containing two round-capped strokes that meet at the bottom of a V. Meaning: **two voices/strokes meeting (“Meet” V)** — connection, not a drink. No droplet, cordial/drink cue, seal, measure, serif or dot-over-i.

**Mark geometry (100 × 100 reference viewBox):**

```svg
<svg viewBox="0 0 100 100" width="48" height="48" aria-hidden="true" focusable="false">
  <rect x="2" y="2" width="96" height="96" rx="24" fill="var(--logo-tile-bg)" stroke="var(--logo-tile-stroke)" stroke-width="3"/>
  <path d="M27 27 L50 74" stroke="var(--logo-stroke-left)" stroke-width="14" stroke-linecap="round" fill="none"/>
  <path d="M73 27 L50 74" stroke="var(--logo-stroke-right)" stroke-width="14" stroke-linecap="round" fill="none"/>
</svg>
```

- **Tile:** rounded square, reference `rect x="2" y="2" width="96" height="96" rx="24"`; corner radius is 24% of the tile. The stroke is inset so the 100-unit box remains the hit/layout box.
- **V strokes:** left `M27 27 L50 74`, right `M73 27 L50 74`, `stroke-linecap="round"`, `fill="none"`, meeting at the shared bottom point `(50, 74)`. The tile hairline stroke-width and V stroke-width scale by size (per owner reference):

| Size token | px | Tile stroke-width (viewBox units) | V stroke-width (viewBox units) | Typical use |
|---|---|---|---|---|
| `--logo-size-lg` | 92 px | 2 | 13 | Brand/hero/app icon master, large lockup |
| `--logo-size-md` | 48 px | 3 | 14 | Auth desktop lockup, dialogs |
| `--logo-size-sm` | 32 px | 3 | 15 | Auth mobile lockup, top-level empty states, favicon source |
| `--logo-size-xs` | 20 px | 4 | 16 | Sidebar footer, compact app chrome; **minimum mark size** |

- **Themes:** Dark variant = tile `#1E1E1C`, tile hairline `#2E2E2B`, left stroke `#EEEEEC` (cream), right stroke `#E5484D` (bright carmine-on-dark; 4.27:1 on tile). Light variant = tile `#EEEEEC`, tile hairline `#D8D6D0`, left stroke `#111110`, right stroke `#C82838` (4.74:1 on tile). Never swap left/right colours, add gradients, outlines/glows, or recolour the right stroke with `#FFB3B1`.
- **Wordmark:** text `Vimto` (standard `i`, no dot/tittle, no special glyph), **Instrument Sans 800, letter-spacing −0.03em, line-height 1**, colour `--color-on-surface`. Accessible name is always "Vimto" (`aria-label="Vimto"`; mark decorative `aria-hidden="true"` when text is adjacent).
- **Lockup:** mark + 12–14 px gap (`--logo-lockup-gap: 12px` compact/mobile/footer, `--logo-lockup-gap-lg: 14px` desktop auth) + wordmark, vertically centred. Wordmark sizes: `--wordmark-size-auth: 34px` (with 48 px mark or 92 px hero), `--wordmark-size-mobile: 26px` (with 32 px mark), `--wordmark-size-footer: 15px` (with 20 px mark). Do not render the wordmark below 15 px.
- **Clear space:** keep clear space of at least 25% of the tile size around the standalone mark and at least the cap-height of the wordmark around the lockup; no text, border or other icon inside it.
- **Placement:** auth card top centre (mark above/left of `Vimto`, then `Welcome back`), Splash/restore, sidebar footer, app icon/favicon. The mark is **not** a status dot, unread badge, avatar fill, button icon, drag handle or decorative watermark. No motif inflation; do not invent alternate marks.

**Logo semantic tokens:**

| Token | Dark | Light | Use |
|---|---|---|---|
| `--logo-tile-bg` | `#1E1E1C` | `#EEEEEC` | Rounded-square tile fill |
| `--logo-tile-stroke` | `#2E2E2B` | `#D8D6D0` | Tile hairline stroke |
| `--logo-stroke-left` | `#EEEEEC` | `#111110` | Left V stroke (cream on dark, ink on light) |
| `--logo-stroke-right` | `#E5484D` | `#C82838` | Right V stroke (bright carmine-on-dark, brand carmine on light) |
| `--logo-size-lg` / `-md` / `-sm` / `-xs` | 92 / 48 / 32 / 20 px | same | Mark sizes |
| `--logo-lockup-gap` / `--logo-lockup-gap-lg` | 12 / 14 px | same | Gap between mark and wordmark |
| `--wordmark-size-auth` | 34 px | same | Desktop auth lockup |
| `--wordmark-size-mobile` | 26 px | same | Mobile auth lockup |
| `--wordmark-size-footer` | 15 px | same | Sidebar footer lockup |
| `--logo-tile-stroke-w-lg/md/sm/xs` | 2 / 3 / 3 / 4 viewBox units | same | Tile hairline width by mark size |
| `--logo-v-stroke-w-lg/md/sm/xs` | 13 / 14 / 15 / 16 viewBox units | same | V stroke width by mark size |

**App icon:** reuse the dark mark on the rounded tile; Windows `.ico` sizes 256/128/64/48/32/16 derived from `--logo-size-lg` geometry (at 16 px use the 20 px stroke proportions); Android adaptive foreground = V strokes within the inner 66% safe zone on `#1E1E1C` background with the tile hairline as part of the foreground/background split. No extra glyphs in the icon.

---

## 4. Spacing

| Token | Value | Export name | Use |
|---|---|---|---|
| `--space-1` | 4 px | gutter-xs | Tight icon/label gaps, pill padding vertical, dot gaps |
| `--space-2` | 8 px | gutter-sm | Sidebar row padding, stacked labels, button inner gap |
| `--space-3` | 12 px | gutter-md | Sidebar outer padding, message avatar gap, row padding, card inner gap |
| `--space-4` | 16 px | gutter-lg | Card padding, stream gap between messages, stack gaps |
| `--space-6` | 24 px | gutter-xl | Content horizontal padding, stream padding top/bottom, section gaps |
| `--space-8` | 32 px | section | Major section separation |
| `--space-page-mobile` | 16 px | page-margin | Mobile screen side margins |

No arbitrary spacings outside the scale except border widths, icon sizes, avatar sizes and layout widths.

---

## 5. Radii

| Token | Value | Export name | Use |
|---|---|---|---|
| `--radius-xs` | 4 px | xs | Tiny labels/kbd hints, dot containers |
| `--radius-sm` | 6 px | sm | Segmented-tab thumb, community badge, small swatch-like chips |
| `--radius-md` | 8 px | DEFAULT | **Buttons, IconButtons, inputs, channel/friend rows, filter rows, sidebar items, community switcher, pills/compact cards** |
| `--radius-lg` | 12 px | md | Message composer card, add-by-username card, On Air card, voice roster cards, self-view PiP, menus, toasts, invite-code box |
| `--radius-xl` | 16 px | lg | Auth card, profile/settings/community-settings dialogs, bottom-sheet top corners, call cards |
| `--radius-2xl` | 24 px | xl | Large media/preview containers if introduced; not used for standard cards |
| `--radius-full` | 9999 px | full | Avatars, status dots, pills/badges, segmented tab track/items in export auth, circular call controls, count badges, call control bar |

Never use `--radius-full` on standard text buttons or inputs. Buttons/inputs are 8 px (`--radius-md`); empty states/empty icons use enclosed Lucide icons or simply typography (no seal/stamp art).

---

## 6. Borders, elevation & interaction

### 6.1 Borders

| Token | Value | Use |
|---|---|---|
| `--border-hairline` | `1px solid var(--color-outline-variant)` | Dividers, sidebar border, header bottom border, card outlines, composer toolbar separator |
| `--border-control` | `1px solid var(--color-border-control)` | Inputs, textarea, select, checkbox/radio boundaries — 3:1 accessible |
| `--border-strong` | `1px solid var(--color-outline)` | Hover/selected outlines where needed, focus-adjacent borders |
| `--focus-ring` | `2px solid var(--color-focus-ring)` | Universal `:focus-visible` outline |
| `--focus-ring-offset` | `2px` | Offset between control and focus ring |
| `--border-width-1` | `1px` | Hairline/control width |
| `--border-width-2` | `2px` | Focus ring, active tab underline, speaking ring |
| `--border-accent` | `1px solid var(--color-accent)` | Focused input border highlight, active accent edge |

### 6.2 Elevation

**Flat by design.** There are no drop-shadow/elevation tokens. Depth is expressed by surface stepping (`--color-surface-lowest` → `--color-surface-low` → `--color-surface` → `--color-surface-high` → `--color-surface-highest`) and hairline borders.

| Token | Value | Use |
|---|---|---|
| `--elevation-none` | `none` | All buttons, cards, sidebar, composer, menus, dialogs, toasts |
| `--overlay-scrim` | `var(--color-scrim)` | Modal/sheet/menu backdrop only (translucent scrim, never a blur) |

- No `box-shadow` for elevation; no glass `backdrop-filter`; no glow; no colored shadows. A 2 px speaking ring and 2 px focus ring are borders/outlines, not shadows.
- Overlays (dialogs, sheets, call stage) sit above the shell via `--z-*` and scrim, not shadow.

### 6.3 Motion

| Token | Value | Use |
|---|---|---|
| `--duration-state` | 120 ms | Hover/press/colour/opacity state changes (buttons, rows, tabs) |
| `--duration-enter` | 200 ms | Surface entry (dialog, menu, sheet, toast) |
| `--duration-exit` | 140 ms | Surface exit/dismiss |
| `--ease-state` | `ease-out` | State-change timing |
| `--ease-enter` | `cubic-bezier(0.2, 0, 0, 1)` | Enter transform/opacity |
| `--ease-exit` | `cubic-bezier(0.3, 0, 1, 1)` | Exit transform/opacity |
| `--motion-reduce-duration` | `0.01ms` | Reduced-motion transition fallback |

**Motion rules:** transitions limited to background-color, color, border-color, opacity and small enter/exit translate/scale (≤4 px / 0.98–1). No press translate, no bounce, no spring, no looping decorative animation, no shimmer; skeletons are static tonal blocks. Speaking ring pulses slowly (2 s) only while audio is detected and becomes a static 2 px success ring under `prefers-reduced-motion: reduce`.

---

## 7. Z-index

| Token | Value | Use |
|---|---|---|
| `--z-base` | 0 | Page content |
| `--z-sticky` | 10 | Sticky stream elements |
| `--z-header` | 20 | Mobile app bar/content header |
| `--z-sidebar` | 30 | Desktop sidebar; mobile navigation drawer |
| `--z-overlay` | 40 | Sheet scrims / drawers |
| `--z-menu` | 50 | Dropdowns, popovers, tooltips anchored in flow |
| `--z-dialog` | 60 | Modals, settings, profile, confirm dialogs |
| `--z-call` | 70 | Full-bleed call overlay |
| `--z-toast` | 80 | Toast region |
| `--z-tooltip` | 90 | Global tooltips |

---

## 8. Layout & breakpoints

| Token | Value | Use |
|---|---|---|
| `--layout-sidebar-w` | 256 px | Single workspace/friends/voice sidebar (desktop) |
| `--layout-content-max` | 768 px (`max-w-3xl`) | Chat stream + composer column |
| `--layout-friends-max` | 896 px (`max-w-4xl`) | Friends/Add-by-username content column (export mock uses `max-w-3xl` = 768 px in `friends_desktop`; `--layout-friends-max` supports the wider target) |
| `--layout-auth-max` | 448 px (`max-w-md`) | Auth card |
| `--layout-mobile-max` | 448 px | Optional mobile centered content cap; mobile content is full width with 16 px pad |
| `--layout-topbar-h` | 56 px | Mobile top bar / export top-bar reference |
| `--layout-header-pad-x` | 24 px | Desktop content header horizontal padding |
| `--layout-header-pad-y` | 16 px | Desktop content header vertical padding |
| `--layout-stream-pad-x` | 24 px | Desktop stream horizontal padding |
| `--layout-stream-pad-y` | 24 px | Desktop stream vertical padding |
| `--layout-mobile-pad` | 16 px | Mobile screen padding |
| `--layout-gap` | 24 px | Major vertical gaps in streams |
| `--layout-card-pad` | 16 px | Card padding (mobile/standard) |
| `--layout-card-pad-lg` | 24 px | Auth/card generous padding |
| `--layout-control-h` | 40 px desktop / 48 px touch | Inputs and standard buttons |
| `--layout-row-h` | 36 px desktop / 48 px touch | Sidebar/filter rows |
| `--layout-touch-min` | 44 px | Android minimum target |
| `--layout-dialog-sm` | 420 px | Confirm/profile dialogs |
| `--layout-dialog-md` | 560 px | Generic dialogs |
| `--layout-dialog-lg` | 720 px | Settings/community-settings dialogs |
| `--breakpoint-mobile` | 768 px | Below: single pane + drawer nav |
| `--breakpoint-compact` | 1024 px | Below: sidebar collapses to overlay drawer |
| `--breakpoint-wide` | 1280 px | Generous desktop target |

Breakpoints are documented as constants; CSS custom properties do not work inside `@media` conditions — declare the same values in the stylesheet's breakpoint constants.

**Shell geometry:**

- **Desktop ≥1024 px:** single 256 px sidebar (`--layout-sidebar-w`) + flexible main canvas; no server icon rail, no permanent right member column. Chat/composer centered at `min(100%, 768px)` with 24 px side padding; Friends content centered at `min(100%, 896px)` (max 768 px acceptable if matching export mock) with 24 px padding; voice stage fills main area. The 56 px top bar from the design-system brief is represented inside the sidebar/canvas header on desktop; mobile gets a 56 px top bar.
- **Compact 768–1023 px:** sidebar becomes an overlay drawer (closed by default; hamburger toggles) over the canvas; content min width 360 px; member popover becomes a dialog/sheet.
- **Mobile <768 px:** single pane; 56 px top bar + bottom composer; sidebar/menus open as overlay drawer/sheet; Friends filters become a horizontal text strip with a 2 px carmine active underline; call stage fills the viewport with safe-area padding.

---

## 9. Iconography

- **Lucide inline SVG only** (ISC): 1.75 px stroke, round caps and joins, `currentColor`, `aria-hidden="true"` + `focusable="false"` when decorative. Do not load Material Symbols or any icon font.
- Sizes: `--icon-size-sm: 16px` inline with labels/inputs; `--icon-size-md: 20px` buttons/nav/call controls; `--icon-size-lg: 24px` empty/error headings; `--icon-stroke: 1.75`.
- Icon-only controls always carry an accessible name and a tooltip on desktop (where space allows); Android exposes the accessible name and visible text labels on primary controls.
- Action map: channels `Hash` / voice `Mic` or `Volume2`; Friends `Users`; Friends/back crumb `Users` or switcher; search `Search`; menu `Menu`; overflow `MoreHorizontal`; send `SendHorizontal`; composer attach `Paperclip` (only if/when file sharing ships; otherwise omit — see UX §9 non-goals) and emoji `Smile` (omit until emoji picker exists; do not ship dead buttons); mute `Mic`/`MicOff`; deafen `Headphones`/`HeadphoneOff`; call `Phone`; video `Video`/`VideoOff`; leave voice/end call `PhoneOff`; add friend `UserPlus`; remove/block `UserMinus`/`Ban`; accept `Check`; decline `X`; copy `Copy`/`Check`; settings `Settings`; sign out `LogOut`; lock `Lock`; invite rotate `RotateCw`; info `Info`; warning `TriangleAlert`; offline `WifiOff`; close `X`; chevron `ChevronDown`.

---

## 10. Component-tier tokens

### 10.1 Button / IconButton

| Token | Value (dark; light inherits via semantic unless noted) | Notes |
|---|---|---|
| `--button-radius` | `var(--radius-md)` | 8 px |
| `--button-height-sm` | 32 px | Compact/desktop dense |
| `--button-height-md` | 40 px | Default desktop |
| `--button-height-lg` | 44 px desktop / 48 px touch | Mobile/touch primary |
| `--button-font` | `var(--type-label)` | 14/20 600 |
| `--button-font-sm` | `var(--type-label-sm)` | 12/16 600 compact actions (e.g., composer Send, small card buttons) |
| `--button-pad-x` | 16 px (md/lg) / 12 px (sm) | Horizontal padding |
| `--button-primary-bg` | `var(--color-primary)` | #C82838 dark / #A50423 light |
| `--button-primary-bg-hover` | `var(--color-primary-hover)` | #B91B2F / #93000A |
| `--button-primary-bg-active` | `var(--color-primary-active)` | #A50423 / #680012 |
| `--button-primary-fg` | `var(--color-on-primary)` | #FFFFFF |
| `--button-secondary-bg` | `var(--color-surface-high)` | Container-high secondary |
| `--button-secondary-bg-hover` | `var(--color-surface-highest)` | — |
| `--button-secondary-fg` | `var(--color-on-surface)` | — |
| `--button-secondary-border` | `var(--border-hairline)` | — |
| `--button-ghost-bg` | `transparent` | — |
| `--button-ghost-bg-hover` | `var(--color-surface-high)` | — |
| `--button-ghost-fg` | `var(--color-on-surface-variant)` | Hover `on-surface` |
| `--button-danger-bg` | `#93000A` dark / `#BA1A1A` light | Destructive solid (confirmation/End Call if using danger token) |
| `--button-danger-bg-hover` | `#A8000C` dark / `#9B1616` light | — |
| `--button-danger-fg` | `#FFDAD6` dark / `#FFFFFF` light | 7.24:1 dark / 6.46:1 light |
| `--button-error-tonal-bg` | `var(--color-error-container)` | #93000A dark / #FFDAD6 light |
| `--button-error-tonal-fg` | `var(--color-on-error-container)` | 7.24:1 both |
| `--button-disabled-bg` | `var(--color-surface-variant)` | Flat, no shadow |
| `--button-disabled-fg` | `var(--color-text-disabled)` | — |
| `--button-icon-gap` | `var(--space-2)` | 8 px |
| `--icon-button-size-sm` | 32 px desktop | 44 px touch minimum |
| `--icon-button-size-md` | 36 px desktop | Circular controls in call = 44 px |
| `--icon-button-radius` | `var(--radius-md)` | Circular only on call overlay controls (`--radius-full`) |

### 10.2 Inputs, auth card, tabs

| Token | Value | Notes |
|---|---|---|
| `--input-bg` | `var(--color-surface-lowest)` | Lowest well |
| `--input-border` | `var(--border-control)` | Accessible 3:1 boundary (`--color-outline`) |
| `--input-border-focus` | `var(--border-accent)` | Accent border + 2 px ring |
| `--input-border-error` | `1px solid var(--color-error)` | Plus icon/message/`aria-invalid` |
| `--input-radius` | `var(--radius-md)` | 8 px |
| `--input-pad-x` | `var(--space-3)` | 12 px |
| `--input-pad-y` | `var(--space-2)` | 8 px |
| `--input-font` | `var(--type-body)` | 15/22 |
| `--input-font-mobile` | `600 16px/22px var(--font-ui)` | Prevent Android zoom |
| `--input-placeholder` | `var(--color-on-surface-variant)` | — |
| `--input-helper` | `var(--type-body-sm)` | Muted below field |
| `--input-mono` | `var(--type-mono)` | Invite code/username field option; invite code input always mono |
| `--auth-card-bg` | `var(--color-surface-low)` | #191918 dark / #F9F9F8 light |
| `--auth-card-border` | `var(--border-hairline)` | 1 px outline-variant |
| `--auth-card-radius` | `var(--radius-xl)` | 16 px |
| `--auth-card-pad` | `var(--space-6)` | 24 px |
| `--auth-card-max-w` | `var(--layout-auth-max)` | 448 px |
| `--auth-card-gap` | `var(--space-4)` | 16 px between blocks |
| `--auth-mark-size` | `var(--logo-size-md)` 48 px desktop / `var(--logo-size-sm)` 32 px mobile | Meet V mark in auth lockup |
| `--auth-wordmark-size` | `var(--wordmark-size-auth)` 34 px desktop / `var(--wordmark-size-mobile)` 26 px mobile | Instrument Sans 800 wordmark |
| `--tabs-track-bg` | `var(--color-surface)` | Segmented auth track (secondary surface) |
| `--tabs-track-radius` | `var(--radius-md)` | 8 px outer; items 6 px |
| `--tabs-pad` | `var(--space-1)` | 4 px track padding |
| `--tabs-item-radius` | `var(--radius-sm)` | 6 px |
| `--tabs-item-active-bg` | `var(--color-surface-highest)` | — |
| `--tabs-item-active-fg` | `var(--color-on-surface)` | — |
| `--tabs-item-fg` | `var(--color-on-surface-variant)` | — |
| `--tab-underline` | `2px solid var(--color-brand)` | Mobile Friends filters underline |

### 10.3 Cards, sidebar, community switcher, On Air, footer

| Token | Value | Notes |
|---|---|---|
| `--card-bg` | `var(--color-surface-low)` | Composer/Add-by-username/On Air cards |
| `--card-bg-high` | `var(--color-surface-high)` | On Air card/rosters |
| `--card-border` | `var(--border-hairline)` | — |
| `--card-radius` | `var(--radius-lg)` | 12 px |
| `--card-pad` | `var(--space-4)` | 16 px; Add-by-username desktop uses 16–24 px |
| `--card-gap` | `var(--space-3)` | 12 px |
| `--sidebar-w` | `var(--layout-sidebar-w)` | 256 px |
| `--sidebar-bg` | `var(--color-surface-low)` | #191918 / #F9F9F8 |
| `--sidebar-border` | `1px solid var(--color-outline-variant)` | Right hairline |
| `--sidebar-pad` | `var(--space-3)` | 12 px |
| `--sidebar-gap` | `var(--space-6)` | 24 px between top block and footer |
| `--sidebar-item-radius` | `var(--radius-md)` | 8 px |
| `--sidebar-item-h` | 36 px desktop / 44 px touch | Row height |
| `--sidebar-item-pad-x` | `var(--space-3)` | 12 px |
| `--sidebar-item-bg-hover` | `var(--color-surface-high)` | — |
| `--sidebar-item-bg-active` | `var(--color-surface-highest)` | Selected channel/filter row |
| `--sidebar-item-fg` | `var(--color-on-surface-variant)` | — |
| `--sidebar-item-fg-active` | `var(--color-on-surface)` | — |
| `--sidebar-dot-size` | 6 px | Active channel/filter carmine dot (`w-1.5`) |
| `--sidebar-unread-size` | 8 px | Unread carmine dot (`w-2`) |
| `--community-badge-size` | 28 px | Community monogram badge |
| `--community-badge-radius` | `var(--radius-sm)` | 6 px |
| `--community-badge-bg` | `var(--color-surface-highest)` | — |
| `--onair-card-bg` | `var(--color-surface-high)` | On Air card on sidebar |
| `--onair-card-radius` | `var(--radius-lg)` | 12 px |
| `--onair-card-border` | `var(--border-hairline)` | — |
| `--onair-dot-size` | 8 px | Success dot + `2 in room` |
| `--sidebar-footer-avatar` | 28 px | Self-row avatar |
| `--sidebar-self-font` | `var(--type-body-sm)` | Username text |
| `--sidebar-wordmark-size` | `var(--wordmark-size-footer)` 15 px | Instrument Sans 800 wordmark beside 20 px Meet V mark in footer |

### 10.4 Chat, messages, composer, friend row, voice/call

| Token | Value | Notes |
|---|---|---|
| `--content-header-border` | `1px solid var(--color-outline-variant)` | Bottom hairline |
| `--content-header-pad-x` | `var(--layout-header-pad-x)` | 24 px desktop / 16 mobile |
| `--content-header-pad-y` | `var(--layout-header-pad-y)` | 16 px desktop / 12 mobile |
| `--chat-max-w` | `var(--layout-content-max)` | 768 px |
| `--chat-pad-x` | `var(--layout-stream-pad-x)` | 24 px desktop / 16 mobile |
| `--chat-pad-y` | `var(--layout-stream-pad-y)` | 24 px desktop / 16 mobile |
| `--chat-message-gap` | `var(--space-4)` | 16 px |
| `--message-avatar-size` | 32 px | Message/stack base avatar |
| `--message-avatar-gap` | `var(--space-3)` | 12 px |
| `--message-name-font` | `var(--type-title-md)` | Author |
| `--message-time-font` | `var(--type-mono)` | `18:04`; desktop hidden until hover/focus with reduced opacity 0→1 (still present in DOM/AT); mobile always visible |
| `--message-body-font` | `var(--type-body)` | 15/22 |
| `--message-row-pad-y` | `var(--space-1)` | 4 px |
| `--message-hover-bg` | `var(--color-surface-low)` | Subtle row wash on hover/focus-within; only on bounded suggestions/lists; messages sit on canvas with quiet inline action buttons |
| `--message-action-size` | 28 px desktop / 44 px touch | Quiet icon/text actions |
| `--composer-bg` | `var(--color-surface-low)` | Card |
| `--composer-border` | `var(--border-hairline)` | — |
| `--composer-radius` | `var(--radius-lg)` | 12 px |
| `--composer-pad` | `var(--space-3)` | 12 px |
| `--composer-gap` | `var(--space-2)` | 8 px |
| `--composer-toolbar-border` | `1px solid var(--color-outline-variant)` | Top hairline above tool row |
| `--composer-tool-size` | 32 px desktop / 44 px touch | Toolbar icon buttons |
| `--send-bg` | `var(--color-primary)` | Carmine Send |
| `--send-fg` | `var(--color-on-primary)` | — |
| `--send-radius` | `var(--radius-md)` | 8 px |
| `--friends-max-w` | `var(--layout-friends-max)` | 896 px (mock uses 768 px) |
| `--friend-row-pad-y` | `var(--space-3)` | 12 px |
| `--friend-row-pad-x` | `var(--space-2)` | 8 px |
| `--friend-avatar-size` | 36 px | Friend/request rows |
| `--friend-action-fg` | `var(--color-on-surface-variant)` | Text actions `Voice`, `Video`, `Remove`; hover `on-surface`; `Remove` hover `--color-error` |
| `--friend-divider` | `1px solid var(--color-outline-variant)` | Between rows |
| `--presence-dot-size` | 10 px | Avatar online dot |
| `--presence-dot-ring` | 2px solid var(--color-surface)` | Cutout ring (match row background) |
| `--voice-roster-w` | 256 px | Roster-first voice sidebar desktop |
| `--voice-roster-bg` | `var(--color-stage-surface)` | #191918 |
| `--voice-roster-row-bg` | transparent | Active speaking row `--color-surface-high` |
| `--voice-roster-row-radius` | `var(--radius-lg)` | 12 px |
| `--speaking-ring` | `2px solid var(--color-success)` | Rings around avatar; paired with `Speaking` text |
| `--speaking-ring-offset` | 2 px desktop roster / 4 px large call avatar | Use `outline` + `outline-offset` or ring box |
| `--voice-control-bg` | `var(--color-surface-high)` | On stage |
| `--voice-control-bg-hover` | `var(--color-surface-highest)` | — |
| `--voice-leave-bg` | `var(--color-primary)` | Carmine `Leave`/`End Call` |
| `--voice-leave-fg` | `var(--color-on-primary)` | — |
| `--voice-controller-bg` | `var(--color-stage-surface)` | Quiet sidebar/bottom controls |
| `--call-avatar-lg` | 112 px | 1:1 call remote avatar (`w-28 h-28`) |
| `--call-avatar-lg-font` | 700 32px/38px `var(--font-ui)` | Instrument Sans display weight for 112 px call avatar initials |
| `--call-pip-w` | 192 px desktop / 120 px mobile | Self-view inset |
| `--call-pip-aspect` | 3 / 4 mobile; 16 / 9 desktop | Export desktop `aspect-video`, mobile `aspect-[3/4]` |
| `--call-pip-bg` | `var(--color-surface-high)` | Stage token |
| `--call-pip-border` | `1px solid #2E2E2B` | Stage border |
| `--call-pip-radius` | `var(--radius-lg)` | 12 px |
| `--call-bar-bg` | `var(--color-stage-surface)` | Control bar pill |
| `--call-bar-border` | `1px solid #2E2E2B` | — |
| `--call-bar-radius` | `var(--radius-full)` | Circular container |
| `--call-control-size` | 44 px | Circular Mute/Camera |
| `--call-control-radius` | `var(--radius-full)` | — |
| `--call-end-height` | 44 px | Carmine End Call pill |
| `--call-end-radius` | `var(--radius-full)` | Export `rounded-full` |
| `--stage-max-w` | 560 px | Optional opaque call card (incoming/outgoing) |
| `--stage-card-bg` | `var(--color-stage-surface)` | — |
| `--stage-card-radius` | `var(--radius-xl)` | 16 px |
| `--stage-card-border` | `1px solid #2E2E2B` | — |

### 10.5 Overlays, menus, toasts, tooltips, pills

| Token | Value | Notes |
|---|---|---|
| `--dialog-bg` | `var(--color-surface-low)` | Legal/error dialogs |
| `--dialog-border` | `var(--border-hairline)` | — |
| `--dialog-radius` | `var(--radius-xl)` | 16 px |
| `--dialog-scrim` | `var(--color-scrim)` | No blur |
| `--dialog-pad` | `var(--space-6)` | 24 px |
| `--sheet-bg` | `var(--color-surface-low)` | Android bottom sheet |
| `--sheet-radius` | `var(--radius-xl) var(--radius-xl) 0 0` | Top corners 16 px |
| `--sheet-handle-bg` | `var(--color-outline)` | 36×4 px non-interactive grabber |
| `--menu-bg` | `var(--color-surface-low)` | Dropdown/popover |
| `--menu-border` | `var(--border-hairline)` | — |
| `--menu-radius` | `var(--radius-lg)` | 12 px |
| `--menu-item-radius` | `var(--radius-md)` | 8 px |
| `--menu-item-h` | 36 px desktop / 48 px touch | — |
| `--menu-item-hover-bg` | `var(--color-surface-high)` | — |
| `--toast-bg` | `var(--color-surface-high)` | Flat, no shadow |
| `--toast-border` | `var(--border-hairline)` | — |
| `--toast-radius` | `var(--radius-lg)` | 12 px |
| `--tooltip-bg` | `var(--color-surface-inverse)` | Inverse chip |
| `--tooltip-fg` | `var(--color-on-inverse)` | — |
| `--tooltip-radius` | `var(--radius-sm)` | 6 px |
| `--pill-bg` | `var(--color-surface)` | Count/status pills, `HD Video` |
| `--pill-border` | `var(--border-hairline)` | — |
| `--pill-radius` | `var(--radius-full)` | Count badge carmine variant: bg `--color-primary`, fg `--color-on-primary` |
| `--pill-pad-x` | 8 px | — |
| `--pill-font` | `var(--type-label-sm)` | Mono for counts/durations (`--type-mono` inside pills) |
| `--pill-h` | 20–24 px | `HD Video` 24 px pill |
| `--badge-radius` | `var(--radius-full)` | Status/role/count badges; no rectangular retro stamps |
| `--avatar-bg` | `var(--color-surface-highest)` | Uniform monogram fill (dark `#31312E` with `#EEEEEC` text; light `#E2E1DE` with `#21201C` text) |
| `--avatar-fg` | `var(--color-on-surface)` | — |
| `--avatar-radius` | `var(--radius-full)` | — |
| `--avatar-stack-overlap` | −6 px | Overlapping small avatars (`-space-x-1.5`) |
| `--avatar-size-xs` | 20 px | Mobile member stack |
| `--avatar-size-sm` | 24 px | On Air/member stack desktop |
| `--avatar-size-md` | 28 px | Sidebar footer, community badge context |
| `--avatar-size-base` | 32 px | Message author avatar |
| `--avatar-size-lg` | 36 px | Friend/request rows |
| `--avatar-size-xl` | 40 px | Voice roster / Phase 1 masthead |
| `--avatar-size-call` | `var(--call-avatar-lg)` | 112 px call overlay avatar |
| `--call-control-bg` | `var(--color-surface-high)` | Circular call overlay control (Mute/Camera) |
| `--call-control-bg-hover` | `var(--color-surface-highest)` | Call control hover |
| `--call-control-fg` | `var(--color-stage-text)` | Call control icon |
| `--empty-icon-color` | `var(--color-on-surface-variant)` | Lucide 24–32 px inside a quiet icon enclosure or plain; no seal/drop art |
| `--skeleton-bg` | `var(--color-surface-high)` | Static tonal bars; no shimmer |
| `--banner-bg` | `var(--color-surface-low)` | Connection/notice strip with hairline border, warning icon accent |
| `--banner-warning-fg` | `var(--color-warning-text)` | Text/icon amber grade |
| `--banner-radius` | `var(--radius-md)` | 8 px if enclosed; or flat full-width strip |

---

## 11. Implementation checklist (for the frontend `tokens.css` reconciliation)

1. Declare all primitives on `:root` (theme-independent), then semantic tokens for dark on `:root, [data-theme="dark"]` and light overrides under `[data-theme="light"]`.
2. Replace the retired identity token names everywhere in `tokens.css`: remove any print-shadow, Drop/Measure/Seal motif, stamp, slip/poster/shell composition, status-band, press-transform or ledger-pattern tokens, and set `--font-mono` to JetBrains Mono only.
3. Bundle **two** local `@font-face` families: Instrument Sans (400/600/700/800 or variable), JetBrains Mono (500) with `font-display: swap`; ship OFL texts; no Google Fonts CDN or network font requests. Remove any serif/display face or import and do not load Material Symbols.
4. Define `:focus-visible { outline: var(--focus-ring); outline-offset: var(--focus-ring-offset); border-radius: inherit; }` and never suppress outlines without an equivalent indicator.
5. Set `--color-border-control` on inputs/checkables (`--color-outline`, 3:1+); use `outline-variant` only for decorative hairlines. Do not copy the mock's `outline-variant` input border alone.
6. Implement the surface stepping and flat elevation exactly: no `box-shadow` elevation, no `backdrop-filter` blur, no gradients except functional media scrims if video legibility requires them; no print shadows.
7. Expose breakpoint constants (`768`, `1024`, `1280`) in one module for `@media`; CSS variables cannot be used there.
8. Implement type roles as semantic utility classes (`.type-display`, `.type-headline`, `.type-title-lg`, `.type-body`, `.type-label`, `.type-mono`…) from the tokens above; apply `font-variant-numeric: tabular-nums` to timers, timestamps and counts. All roles resolve to Instrument Sans or JetBrains Mono; no serif role exists.
9. Implement `@media (prefers-reduced-motion: reduce)` to remove transforms, entry/exit slides, speaking-ring pulse and shimmer; durations fall back to `--motion-reduce-duration`; keep static rings/labels.
10. Replace the antialiased dark body default: `background: var(--color-bg); color: var(--color-on-surface); font: var(--type-body);`; ensure `[data-theme="light"]` sets the matching colour-scheme.
11. Use `--color-accent` for brand text/links/icons on both themes (`#FFB3B1` dark / `#A50423` light); never set body text to `#C82838` on dark.
12. Use `--color-success-text` / `--color-warning-text` for status words/icons; reserve raw `#30A46C`/`#E5A000` for fills, dots and rings.
13. Verify contrast pairs in CI whenever a token changes: all rows in §2.3 both themes; text ≥4.5:1, UI boundaries/focus/presence ≥3:1.
14. Match the single-sidebar shell (§8): no server icon rail, no permanent right member column; sidebar width 256 px; chat stream/composer `max-w-3xl`; Friends `max-w-4xl` (768 px mock acceptable); auth card `max-w-md`.
15. Icons and logo: inline Lucide SVGs, stroke 1.75, round caps/joins; no emoji, no Material Symbols, no icon fonts. Remove retired motif/tittle components. Implement the Meet V mark from §3.3 as one inline SVG component (tile + two strokes) with 92/48/32/20 px size tokens and the Instrument Sans 800 `Vimto` wordmark; the wordmark is plain text (no dot, no special `i`, no serif), accessible name "Vimto".
