import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// Vimto desktop/web frontend.
// Port 1420 is fixed so Tauri's devUrl (tauri.conf.json) always matches.
export default defineConfig({
  plugins: [react()],
  // Keep Vite's terminal output intact when Tauri wraps the dev server.
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
  },
  envPrefix: ['VITE_', 'TAURI_ENV_*'],
  build: {
    // ES2021 keeps output compatible with older Android System WebViews.
    target: 'es2021',
  },
});
