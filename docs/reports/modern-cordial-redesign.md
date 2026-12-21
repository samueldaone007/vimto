# Modern Cordial Redesign + "Meet V" Logo Report

**Status:** Complete and deployed (hosted web + rebuilt installers). Supersedes the Cordial Press visual identity.

## Why
The previous Cordial Press identity (Fraunces serif + warm paper + numbered ledger + stamps/seals + drop motif) read as "AI-generated" and drifted toward referencing the Vimto drink brand. Owner picked a new direction from a Google Stitch export ("Vimto — Modern Cordial") and approved a new logo concept ("Meet V").

## New identity — "Vimto — Modern Cordial"
- **Palette:** Radix-style sand/charcoal dark (`#111110` canvas, `#191918` sidebar, `#1E1E1C` container, `#262624` high, `#31312E` highest, `#2E2E2B` hairline) + carmine `#C82838` primary (white text 5.5:1; dark accent text `#FFB3B1`), success `#30A46C` (dark text grade `#3DD68C`), warning `#E5A000` (`#8A5A00` light text), error `#FFB4AB`/`#93000A`; full light theme (`#FDFDFC` surfaces, primary `#A50423`).
- **Type (free/OFL, self-hosted woff2):** **Instrument Sans** (all UI/display/wordmark; 30 KB variable) + **JetBrains Mono** (timestamps/codes; 40 KB variable). **Fraunces and Azeret Mono removed** entirely; no serif.
- **Logo — Concept A "Meet" V:** rounded tile + two round-capped strokes joining into a V (dark: tile `#1E1E1C`, hairline `#2E2E2B`, left `#EEEEEC`, right `#E5484D`; light: tile `#EEEEEC`, hairline `#D8D6D0`, left `#111110`, right `#C82838`), sizes 92/48/32/20 with scaled stroke widths; wordmark `Vimto` Instrument Sans 800, -0.03em. No droplet/seal/dot/tittle/cordial cues. New app icon master + full regenerated icon set + web favicon.
- **Shape/depth/motion:** radii 4/6/8/12/16/24/full; flat tonal stepping + 1px hairlines; control boundaries use `#7C7B74`/`#8D8D86` (contrast); dark focus ring `#FFB3B1`; 120/200/140 ms motion; reduced motion honored. No print shadows, stamps, numbered ledger, all-caps overlines.
- **Shell (no Discord structure):** one **256 px sidebar** (community switcher, plain channel rows with carmine active/unread dots, On Air card, footer user + wordmark/status) + **centered content stream** (`max-w-3xl` chat = 768 px; Friends `max-w-4xl` = 896 px). No server icon rail, no permanent member column, no Search/attach/emoji dead controls.
- **Friends:** sidebar filters (People / Online / Requests badge / Blocked), add-by-username card on People, friend rows with quiet Voice/Video/Remove actions; existing call, block, request, presence, realtime logic unchanged.
- **Voice/Calls:** roster-first ON AIR view, circular avatars with speaking rings, dark call stage (voice avatar / video PiP), carmine End Call/Leave, existing permissions/exclusivity/flows unchanged.
- **Auth:** centered `max-w-md` card, segmented **Sign In | Create Account** tabs, rounded fields on lowest surface, **Registration code** only on Create Account, carmine submit, `Welcome back` copy; cookie-session/Tauri keyring behavior unchanged.

## Docs & code
- `docs/design/{BRAND,DESIGN_TOKENS,COMPONENTS,UX_SPEC,WIREFRAMES}.md` rewritten for Modern Cordial + Meet V (87 contrast pairs computed, 0 mismatches; 22 wireframes).
- Frontend: `apps/desktop` tokens/CSS/components/screens restyled; new `LogoMark.tsx`, `WorkspaceSidebar.tsx`; deleted `CordialMotifs`, `CommunityPlate`, `UnreadDropMarker`, `CommunityRail`, `ChannelSidebar`, old fonts; new fonts `Instrument Sans` + `JetBrains Mono` with OFLs; app icon + all Tauri icons regenerated; new inline SVG favicon; README updated.

## Verification
- Frontend: `pnpm typecheck` + `pnpm build` pass (default + hosted flag build); headless Edge E2E two accounts **35/35** (auth tabs, single sidebar, centered chat, live messaging, Friends filters/add/online row, voice tiles + On Air card, 1:1 voice + video calls, settings/invites/profile dialogs, light theme, 390 px compact screens, 0 console errors) + auth visual smoke **7/7**.
- Greps: raw hex only in `tokens.css` (+ isolated logo assets); 0 unresolved CSS vars; 0 `localStorage`/`sessionStorage`; 0 residual Cordial Press/Fraunces/Azeret/CordialDrop/Vımto references.
- Backend unchanged: 212 tests passing at last run.
- Colors: dark body 16.26:1, muted 9.01:1, primary button 5.50:1; light body 16.02:1; control borders 4.14 dark / 3.34 light; status text grades all AA.

## Deployment
- Hosted web rebuilt with `VITE_API_URL=https://api.vimto.duckdns.org` + `VITE_WEB_COOKIE_SESSIONS=true` and shipped to `/srv/vimto/web`: `index-B1K2kDZz.js` (1,070,258 B), `index-CFccIHRH.css` (102,064 B), Instrument Sans (30,092 B), JetBrains Mono (40,404 B), Meet V `favicon.ico` (11,698 B). Verified live: index/JS/CSS 200, old bundle 404, unknown path 404, favicon 200, bundle refs hosted API.
- Desktop installers rebuilt (hosted API baked, new icon/assets): `apps/desktop/src-tauri/target/release/bundle/msi/Vimto_0.1.0_x64_en-US.msi` (3.02 MiB) and `bundle/nsis/Vimto_0.1.0_x64-setup.exe` (2.12 MiB); release exe 8.6 MB launched successfully.
- **Nginx hardening (server-side, applied 2026-12-21):** query-stripped `vimto_masked` log format; per-site logs `/var/log/nginx/vimto-{api,web,livekit}.access.log` (0 tickets/access tokens in new logs); removed SPA catch-all (unknown paths 404; only `/`, `/index.html`, real assets), dotfiles/sourcemaps blocked, real `/favicon.ico`, `/robots.txt` Disallow, security headers on all web responses. Backups in `/root/nginx-backups-vimto-20261221/`. Host-nginx configs remain server-side only (not yet a repo template).

## Follow-ups / unverified
- Native keyring E2E + real mic/camera on the new build (release window opened; automated tests used fake media / local API).
- Local dev LiveKit webhook returned 401 during E2E (local `LIVEKIT_API_SECRET` vs dev container mismatch) — hosted webhook path unaffected (owner + friend live test passed before redesign).
- Host-nginx template, trusted-proxy client-IP rate limits, restore drill, 20-VU load test remain open from Phase 8.
