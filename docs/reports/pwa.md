# PWA Report — Installable hosted web app (iOS-first)

**Status:** Complete and deployed to https://vimto.duckdns.org. Hosted live verification passed 22/22 with headless Edge (HTTPS, clean profile). Real-device confirmation (iPhone Safari / Android Chrome install) still recommended.

## Why
The hosted web app is primarily for **iPhone** users. As an installable PWA it gets a home-screen icon (Meet V), full-screen standalone window without Safari chrome, its own persistent cookie storage (sign in once inside the installed app), and faster launches from a cached app shell.

## What was built (`apps/desktop`)
- **Manifest** `public/manifest.webmanifest`: name/short_name `Vimto`, `start_url`/`scope` `/`, `display: standalone`, `theme_color`/`background_color` `#111110`, icons 192 (any), 512 (any), 512 **maskable**.
- **Icons** `public/icons/` generated from the Meet V master geometry, all opaque `#111110`: `icon-192.png` (192×192, 2,786 B), `icon-512.png` (512×512, 8,586 B), `maskable-512.png` (512×512, 7,681 B, mark at 72% inside safe zone), `apple-touch-icon.png` (180×180, 2,562 B). Existing `/favicon.ico` (Meet V `icon.ico`) served for legacy favicon requests.
- **Service worker** `public/sw.js` (hand-written, zero new deps) + build-only Vite plugin in `vite.config.ts` that injects a content-hashed precache list and `BUILD_ID` into `dist/sw.js` (`__VIMTO_PRECACHE__`, `__VIMTO_BUILD_ID__`):
  - Cache `vimto-shell-<BUILD_ID>`; install `cache.addAll(PRECACHE)` + `skipWaiting`; activate deletes old `vimto-shell-*` caches + `clients.claim`.
  - GET + same-origin only. Navigations: network-first → cached `/index.html` fallback. `/assets/*`, `/icons/*`, `/manifest.webmanifest`, fonts: cache-first. Never intercepts/caches cross-origin API (`api.vimto.duckdns.org`), LiveKit `wss://`, non-GET, `/v1/*`, `/internal/*`, `/sw.js`, or any cookie/auth/API data.
  - Registration in `src/lib/pwa.ts` from `main.tsx`: only `import.meta.env.PROD && !isTauriRuntime() && 'serviceWorker' in navigator` — never in Vite dev or Tauri.
- **Install hints** (`PwaInstallHint.tsx`, `pwa.ts`): Chrome/Android/desktop `beforeinstallprompt` → **Install app** item in desktop switcher menu + compact nav sheet (consumes event once, hidden while standalone/dev/Tauri/after install); iOS Safari (not standalone) → in-flow dismissible note “Add Vimto to your Home Screen: tap Share, then Add Home Screen.” State is in-memory only (zero `localStorage`/`sessionStorage`).
- `index.html`: manifest link, `apple-touch-icon` 180, `apple-mobile-web-app-capable`, `apple-mobile-web-app-status-bar-style: black-translucent`, `apple-mobile-web-app-title: Vimto`, existing `theme-color` + inline SVG favicon.
- **Nginx (host `vimto-web`, server-side)**: `/etc/nginx/mime.types` gained `application/manifest+json webmanifest`; explicit `location = /sw.js` (`Cache-Control: no-cache, no-store, must-revalidate`, `Service-Worker-Allowed: /`, security headers, no access log) and `location = /manifest.webmanifest` (no-cache, security headers, MIME from mime.types); icons served as real files; no SPA catch-all needed (offline fallback uses cached `/index.html`). Backups in `/root/nginx-backups-vimto-20261221/` (`mime.types`, `vimto-web.pre-pwa`).
- README (`apps/desktop`) updated with PWA install paths, cache policy, limits, verification.

## Deployed build
- `https://vimto.duckdns.org`: `index-BtTa4Ivs.js` (1,073,078 B), `index-BvN-JU-D.css` (103,031 B), Instrument Sans (30,092 B), JetBrains Mono (40,404 B), `sw.js` (4,093 B, `BUILD_ID = 6da32d8121aa`), `manifest.webmanifest` (716 B), `icons/*`, `favicon.ico`. Old bundle 404.

## Verification
- `pnpm typecheck` + `pnpm build` pass (default + hosted flags); `node --check dist/sw.js` pass; hosted `sw.js` precache verified to include the current JS/CSS/fonts/icons.
- Local headless PWA suite **15/15** (manifest, SW register/control, cache contents exclude `/v1/`/cross-origin/`sw.js`, offline reload + fresh navigation render shell with fonts, online recovery, iOS hint show/dismiss/standalone-hidden, Tauri guard no registration/hint) + install UI **8/8** (synthetic `beforeinstallprompt`: Install app menu item desktop + compact, prompt called once, hidden standalone; iOS hint fits 390 px).
- **Hosted live HTTPS E2E (headless Edge, clean profile) 22/22:** manifest 200 `application/manifest+json` (name/display/start_url/scope/colors/3 icons); 1 SW registration `https://vimto.duckdns.org/sw.js` scope `/`; after reload `serviceWorker.controller` set; Cache Storage only `vimto-shell-6da32d8121aa` with the 11 same-origin shell entries (no `/v1/`, `/internal/`, cross-origin, `/sw.js`); **CDP offline** reload + fresh navigation render cached shell (title Vimto, `#111110`, RestoreFailed “You're offline / Your saved session is still in this browser. Reconnect and try again.”), both fonts loaded from cache, online recovery back to Login; iOS UA 390 px hint visible exact copy + dismissible + no overflow + `localStorage/sessionStorage` length 0, hidden with `navigator.standalone = true`; live headers/assets/icons verified (`sw.js` no-store + `Service-Worker-Allowed: /`, manifest no-cache, icons 200 PNG). Zero uncaught exceptions / console errors (only expected 401 refresh + offline network entries). No throwaway hosted users created.
- Greps: raw hex only `tokens.css`/logo/icon sources; 0 storage refs; 0 unresolved CSS vars; 0 retired brand refs.
- Local dev cleanup note: `pwa_check_01` test user exists only in the local dev DB (Docker/Postgres were stopped at cleanup time).

## What this changes for iPhone users
- Share → **Add to Home Screen** → Vimto opens full-screen standalone with Meet V icon + dark status bar; cookie session persists across launches inside the installed app (own storage separate from Safari; sign in once). Works on iOS 15.4+ manifest/standalone (older via `apple-mobile-web-app-capable`).
- **Still unsupported on iOS:** keeping a call alive when the app is backgrounded/locked (OS suspends WebKit + WebRTC), and ringing while the app is closed. That needs Web Push for installed PWAs (iOS 16.4+, VAPID + push subscriptions backend, notification → open → Accept within ring window) and/or a native Android build (foreground service + FCM). Offline = shell only (no cached message data); voice/calls need network.

## Still to verify on real devices
- iPhone Safari: hint, Share → Add to Home Screen, standalone launch (black-translucent status bar + apple-touch icon), sign-in cookie persistence in standalone, airplane-mode relaunch shows cached shell/offline restore.
- Android/desktop Chrome: genuine install prompt → standalone launch + offline launch (live test used synthetic `beforeinstallprompt`).
