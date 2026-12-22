import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import App from './App';
import { initPwa, registerServiceWorker } from './lib/pwa';
import './styles/tokens.css';
import './styles/global.css';
import './styles/components.css';
import './styles/auth.css';
import './styles/shell.css';
import './styles/workspace.css';
import './styles/chat.css';
import './styles/friends.css';
import './styles/voice.css';
import './styles/calls.css';
import './styles/dms.css';
import './styles/screen-share.css';

// Modern Cordial is dark-first (no data-theme attribute). Mirror the OS light
// preference onto data-theme="light" so the light token layer is reachable.
// index.html sets the initial value before first paint; keep it in sync here.
const lightScheme =
  typeof window.matchMedia === 'function' ? window.matchMedia('(prefers-color-scheme: light)') : null;

function applyThemePreference(): void {
  if (lightScheme?.matches) {
    document.documentElement.dataset.theme = 'light';
  } else {
    delete document.documentElement.dataset.theme;
  }
}

applyThemePreference();
lightScheme?.addEventListener('change', applyThemePreference);

// PWA: install hints + production-only, non-Tauri service worker.
initPwa();
registerServiceWorker();

const rootElement = document.getElementById('root');

if (!rootElement) {
  throw new Error('Vimto failed to start: #root element was not found in index.html');
}

createRoot(rootElement).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
