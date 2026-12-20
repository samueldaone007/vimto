# ADR-0008: Client Strategy — Tauri 2 for Windows PC and Android

- **Status:** Accepted
- **Date:** 2026-12-20

## Context

Users are on Windows PCs and Android phones. There are no macOS or Linux desktop users to support. The team is small, so maintaining separate native codebases (e.g., Swift/Kotlin or .NET + Android) for each platform is not practical. The client needs text chat, WebSocket real-time updates, and — critically — WebRTC audio/video capture (microphone, and camera for video calls), plus secure storage for refresh tokens.

Tauri 2 offers a single web-frontend codebase (React + TypeScript + Vite) hosted in a Rust-backed shell on both Windows and Android (using the Android System WebView, which is Chromium-based). However, WebRTC capture inside the Tauri Android shell — runtime permissions, audio routing, and WebView behavior — is less proven than in a plain browser and is a real delivery risk for voice/calls. Capacitor is an alternative Android shell wrapping the same web app if Tauri mobile proves inadequate.

## Decision

- Use **Tauri 2 + React + TypeScript** with **Vite** and **pnpm**, located in `apps/desktop`.
- **Windows PC** is the first desktop target. There is **no Linux desktop client**.
- **Android** uses the **same React app** through Tauri 2's mobile target. Android project initialization is deferred to the Phase 6 spike.
- The frontend stays **independent of backend internals**: it communicates only through the documented HTTP/WS protocol ([../PROTOCOL.md](../PROTOCOL.md)), so other shells or native clients can be added later without touching backend code or frontend data logic.
- `apps/desktop/src-tauri` is **excluded from the root Cargo workspace** so the frontend shell's Rust dependencies and build profile stay independent of the backend workspace.
- **Phase 6 gate:** run a time-boxed WebRTC spike on Windows and Android devices before building any call UI. Prove:
  1. Microphone capture and playback work in the Tauri Android shell.
  2. Camera capture works for video calls.
  3. Runtime permission prompts behave correctly (and can be triggered only after an explicit Join/accept action).
  4. Audio routing (speaker/earpiece/Bluetooth) is acceptable on Android.
- If the spike fails, **fall back to a Capacitor Android shell** around the same React app. A single protocol boundary keeps this switch contained to the shell and native permission plugins.
- **Voice UX guardrails:** the microphone is acquired only after an explicit user "Join" (never on app open). Mute and deafen are client-side state only, not LiveKit grant changes.
- **Token storage:** refresh tokens are stored in OS secure storage (Tauri stronghold/keychain/keystore or equivalent platform secure storage), never `localStorage`/web storage.
- **Dev workflow:** `pnpm --dir apps/desktop install`, `pnpm --dir apps/desktop dev` (Vite on 1420), `pnpm --dir apps/desktop tauri dev`. `VITE_API_URL` defaults to `http://127.0.0.1:8080`. CORS on the API allows the Tauri/Vite origins.

## Consequences

### Positive

- One React/TypeScript codebase serves Windows and Android, keeping UI and protocol logic shared.
- Desktop installers are small compared to Electron, and the Rust toolchain is already in use on the project.
- Keeping the frontend protocol-only preserves the option of a future web or native client and makes the API the single source of truth.
- A concrete spike and fallback plan de-risks the largest client unknown before costly UI work.

### Negative

- Tauri 2 mobile is younger than Capacitor/React Native; plugin gaps (WebRTC, secure storage, permissions) may force custom native code or the Capacitor fallback.
- Android System WebView varies across devices/OEMs; behavior must be tested on real hardware, not just emulators.
- Tauri's Rust shell adds build complexity (WebView2 on Windows, Android SDK/NDK toolchains) and is intentionally outside the backend workspace, so it has a separate build/CI story.
- No Linux desktop client means Linux users need the web app or are unsupported.
- Background notifications/ringing on Android will be limited until push notifications (backlog) exist.

### Follow-ups

- Phase 6: execute the spike with explicit pass/fail criteria and record the outcome; if fallback is triggered, add an ADR superseding or amending this one.
- Define the secure-storage adapter and single-flight token refresh in the frontend before auth UI ships.
- Keep protocol types in the frontend aligned with [../PROTOCOL.md](../PROTOCOL.md); avoid importing backend code or generated internals that tie the app to crate structure.
- Android init/build docs and any mobile CI are added when the spike lands, not before.
