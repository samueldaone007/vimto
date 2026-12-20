# Vimto Desktop

Vimto's desktop client: a single **React 19 + TypeScript + Vite** frontend wrapped in a **Tauri 2** shell.

- **Windows PC** (Tauri 2 desktop) is the current PC target.
- **Android** (Tauri 2 mobile, reusing the same frontend) is deferred to a later phase, pending a
  WebRTC / microphone-permission spike. The layout is responsive down to ~360px and the Vite build
  targets `es2021` so it stays WebView-friendly.
- The frontend only talks to the backend through HTTP/WS APIs (`VITE_API_URL`); it never depends on
  backend internals.

> Phase 0 status: the app is a shell showing the **Cordial Ink** brand (Fraunces wordmark, system UI
> text) plus a **Backend connection** card that calls `GET {VITE_API_URL}/healthz` on mount and on
> **Retry**. There is no login or chat yet. Dark ink is the default theme; the token layer includes a
> complete light mapping, applied automatically when the OS prefers light (`data-theme="light"`).

## Prerequisites

| Tool | Notes |
| --- | --- |
| Node.js | 20.19+ or 22.12+ (developed on v24.21) |
| pnpm | 12.15.0 is pinned via `packageManager` in `package.json` |
| Rust | stable toolchain, 1.77.2+ (for the Tauri shell) |
| Windows build tools | MSVC C++ Build Tools + Windows SDK (Tauri's standard Windows prerequisites) |
| WebView2 | Preinstalled on Windows 10/11; otherwise install the Evergreen Runtime |

## Commands

Run everything from `apps/desktop/`:

```powershell
pnpm install        # install JS dependencies (pnpm-lock.yaml is committed)
pnpm dev            # Vite dev server only, http://localhost:1420 (strict port)
pnpm typecheck      # tsc --noEmit
pnpm build          # tsc --noEmit && vite build -> dist/
pnpm preview        # serve the production build locally
pnpm tauri dev      # run the Tauri desktop window (starts `pnpm dev` for you)
```

`pnpm tauri dev` is the normal way to run the Windows desktop app. The Vite dev server is pinned to
port **1420** (`strictPort: true`) because `src-tauri/tauri.conf.json` points `devUrl` at
`http://localhost:1420`.

Rust-side sanity check without launching the app:

```powershell
cargo check --manifest-path src-tauri/Cargo.toml
```

`src-tauri/Cargo.toml` declares an empty `[workspace]` so it stays independent of the repository-root
Rust workspace.

## Environment variables

Copy `.env.example` to `.env` (gitignored) and adjust as needed:

| Variable | Default | Purpose |
| --- | --- | --- |
| `VITE_API_URL` | `http://127.0.0.1:8080` | Base URL of the Vimto backend HTTP API. Trailing slashes are stripped. |

The health check calls `GET {VITE_API_URL}/healthz` with a 5 second timeout. In the **Unreachable**
state the card shows the target URL and the error hint so misconfiguration is obvious.

### Android (later phase)

Do not initialize Android now. When the mobile phase starts (after the WebRTC/mic-permission spike):

```powershell
pnpm tauri android init
pnpm tauri android dev
```

On an Android emulator or physical device, `127.0.0.1` refers to the device itself, not your PC, so a
backend on the dev machine needs one of:

- `VITE_API_URL=http://<your-PC-LAN-IP>:8080` (ensure the backend binds a reachable interface and
  Windows Firewall allows it), or
- `adb reverse tcp:8080 tcp:8080` and keep `VITE_API_URL=http://127.0.0.1:8080` (also cover the Vite
  dev port if testing a live dev server on a physical device).

## Project layout

```
apps/desktop/
├─ index.html                 # Vite entry, title "Vimto", theme-color meta
├─ package.json               # vimto-desktop, pnpm@12.15.0, scripts
├─ pnpm-lock.yaml             # committed lockfile
├─ vite.config.ts             # React plugin, port 1420, envPrefix VITE_/TAURI_ENV_*, target es2021
├─ tsconfig.json              # strict + noUncheckedIndexedAccess, bundler resolution, ES2021
├─ .env.example               # VITE_API_URL=http://127.0.0.1:8080
├─ src/
│  ├─ main.tsx                # React 19 createRoot + StrictMode, imports tokens.css/global.css
│  ├─ App.tsx                 # Phase 0 shell + "Backend connection" card
│  ├─ vite-env.d.ts           # typed ImportMetaEnv (VITE_API_URL?)
│  ├─ lib/api.ts              # API_BASE_URL, HealthResponse, getHealth() (5s timeout)
│  ├─ assets/fonts/
│  │  ├─ fraunces-latin-full-normal.woff2  # bundled Fraunces variable (Latin, ~118 KB)
│  │  └─ OFL.txt                            # SIL Open Font License 1.1 for Fraunces
│  └─ styles/
│     ├─ tokens.css           # Cordial Ink tokens generated from docs/design/DESIGN_TOKENS.md
│     └─ global.css           # reset, layout, card, status callouts, focus, reduced motion
└─ src-tauri/
   ├─ Cargo.toml              # vimto-desktop, lib vimto_desktop_lib, standalone [workspace]
   ├─ build.rs                # tauri_build::build()
   ├─ tauri.conf.json         # Tauri 2 config: window 1280x800 (min 360x600), bundle icons
   ├─ capabilities/default.json  # core:default for the "main" window
   ├─ icons/                  # app-icon.svg source + generated PNG/ICO/ICNS/Android/iOS sets
   └─ src/{main.rs,lib.rs}    # thin entry point calling vimto_desktop_lib::run()
```

## Styling — Cordial Ink

No CSS framework. `src/styles/tokens.css` is a faithful translation of
`docs/design/DESIGN_TOKENS.md` (Cordial Ink): primitives on `:root`; dark semantic tokens on
`:root, [data-theme="dark"]`; light overrides on `[data-theme="light"]`; component tokens; type
roles; spacing, radii, borders, elevation, motion, z-index, layout and stage tokens. Keep it in sync
with that document — do not add raw hex values to component CSS.

- **Surfaces:** warm ink canvas `#171411` (dark default) with a flat `surface-1` card and hairline
  border; light mode uses oat-paper surfaces if `data-theme="light"` is set.
- **Accent:** deep ruby-carmine **Cordial** red is reserved for the primary action (`Retry`) and
  focus is a 2 px token ring. Status uses semantic tones with an icon plus text: checking = info
  teal, connected = green success, unreachable = vermilion danger + error copy.
- **Theme hook:** `index.html` sets `data-theme="light"` on `<html>` before first paint when the OS
  reports `prefers-color-scheme: light`, and `src/main.tsx` keeps it in sync if the OS preference
  changes. Dark is the default when no preference is expressed. There is no in-app theme toggle yet;
  remove or gate the hook if the product later decides v1 ships dark-only.
- `src/styles/global.css` holds the reset, layout (usable down to 320px, comfortable at 360px),
  `:focus-visible` ring, `.visually-hidden` helper, `prefers-reduced-motion` zeroing, and a
  forced-colors fallback.

### Fonts & licensing

- **Fraunces** (Undercase Type / The Fraunces Project Authors) is the only bundled webfont, used
  solely for the wordmark and the small brand mark's `V` (display `opsz`/`SOFT`/`WONK` axes in
  `global.css`). It is loaded via a local `@font-face` in `tokens.css` from
  `src/assets/fonts/fraunces-latin-full-normal.woff2` (Latin subset, variable weight 100–900,
  `font-display: swap`) — no CDN and no runtime network request.
- License: **SIL Open Font License 1.1**; the full text ships next to the font at
  `src/assets/fonts/OFL.txt` (copied from `@fontsource-variable/fraunces@5.3.2`). Include it in the
  app's third-party notices when packaging releases. The `@fontsource-variable/fraunces` package is
  not a runtime or dev dependency; only the font file and license are vendored.
- All UI text stays on the platform system stack (`--font-ui`: Segoe UI Variable on Windows,
  Roboto on Android, with Arial/Helvetica fallbacks). No Inter/Poppins/etc.
- For non-Windows-only icons, note `src-tauri/icons/app-icon.svg` follows the **Windows** icon rule
  (warm-ink field, cream `V`, one Cordial dot). The Android adaptive variant (flat Cordial field)
  is deferred with the Android phase.

## Security notes (Phase 0)

- `app.security.csp` is `null` in `tauri.conf.json` for Phase 0; tighten it (explicit `connect-src`
  for the backend origin, etc.) before shipping real features.
- Only the `core:default` capability is granted; no custom Tauri commands exist yet.
- Android signing keys, CSP hardening and release bundling are out of scope for Phase 0.

## Regenerating icons

Edit `src-tauri/icons/app-icon.svg` (512×512 source), then:

```powershell
pnpm exec tauri icon src-tauri/icons/app-icon.svg
```

`tauri.conf.json` references `icons/32x32.png`, `icons/128x128.png`, `icons/128x128@2x.png`,
`icons/icon.icns` and `icons/icon.ico`, which are part of the generated set. The Cordial Ink mark is
a flat `#1D1915` field with a cream `#F4EEE3` serif `V` and a single Cordial `#B02042` dot — no
gradients, glows or baked shadows. `tauri icon` also emits Android/iOS sets from the same SVG for the
deferred mobile phase.

## Troubleshooting

- **Unreachable card**: confirm the backend is running (`curl http://127.0.0.1:8080/healthz`), check
  `.env` / `VITE_API_URL`, and remember Vite only reads `VITE_*` variables at dev-server start
  (restart `pnpm dev` / `pnpm tauri dev` after changing `.env`).
- **CORS errors**: a browser/dev-server origin differs from the Tauri webview origin; make sure the
  backend allows the origin you are testing from.
- **Port 1420 already in use**: another Vite instance is running; stop it (the strict port is
  intentional so Tauri always finds the right server).
