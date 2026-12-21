import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { defineConfig, type Plugin } from 'vite';
import react from '@vitejs/plugin-react';

// Emit dist/sw.js from public/sw.js with the hashed build assets + icons
// injected into the precache list. Runs after Vite has written the bundle.
function vimtoPwaServiceWorker(): Plugin {
  let outDir = '';
  let rootDir = '';
  return {
    name: 'vimto-pwa-service-worker',
    apply: 'build',
    configResolved(config) {
      rootDir = config.root;
      outDir = resolve(config.root, config.build.outDir);
    },
    closeBundle() {
      const templatePath = resolve(rootDir, 'public/sw.js');
      const targetPath = join(outDir, 'sw.js');
      if (!existsSync(templatePath) || !existsSync(targetPath)) return;
      const template = readFileSync(templatePath, 'utf8');

      const assetsDir = join(outDir, 'assets');
      const assets = existsSync(assetsDir)
        ? readdirSync(assetsDir)
            .filter((name) => /\.(js|css|woff2)$/.test(name))
            .sort()
            .map((name) => `/assets/${name}`)
        : [];

      const icons = [
        '/icons/icon-192.png',
        '/icons/icon-512.png',
        '/icons/maskable-512.png',
        '/icons/apple-touch-icon.png',
      ].filter((rel) => existsSync(join(outDir, rel.slice(1))));

      const precache = ['/', '/index.html', '/manifest.webmanifest', ...icons, ...assets];
      const buildId = createHash('sha256')
        .update(template)
        .update(JSON.stringify(precache))
        .digest('hex')
        .slice(0, 12);

      const output = template
        .replace('__VIMTO_BUILD_ID__', buildId)
        .replace('/*__VIMTO_PRECACHE__*/[]', JSON.stringify(precache, null, 2));
      if (output === template || output.includes('__VIMTO_BUILD_ID__')) {
        throw new Error('vimto-pwa-service-worker: failed to inject build id/precache into sw.js');
      }
      writeFileSync(targetPath, output);
    },
  };
}

// Vimto desktop/web frontend.
// Port 1420 is fixed so Tauri's devUrl (tauri.conf.json) always matches.
export default defineConfig({
  plugins: [react(), vimtoPwaServiceWorker()],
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
