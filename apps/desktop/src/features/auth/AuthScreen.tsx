// Auth screen shell — centered Modern Cordial card (max-w-md, rounded 16px)
// on the canvas. Brand lockup, editorial title, segmented Sign In / Create
// Account control, and the active form. Browser-preview and cookie notes stay
// quiet muted text below the card.

import { useCallback, useEffect, useRef, useState, type KeyboardEvent as ReactKeyboardEvent } from 'react';
import { Icon } from '../../components/Icon';
import { PwaInstallHint } from '../../components/PwaInstallHint';
import { Wordmark } from '../../components/Wordmark';
import { isTauriRuntime } from '../../lib/secure-store';
import { usesWebCookieSessions } from '../../lib/session-mode';
import { useMediaQuery } from '../../lib/useMediaQuery';
import type { LoginInput, RegisterInput } from '../../lib/auth-api';
import type { AuthNotice, RegisterResult } from './AuthProvider';
import { LoginForm } from './LoginForm';
import { RegisterForm } from './RegisterForm';
import { SessionPersistenceNote } from './SessionPersistenceNote';

interface AuthScreenProps {
  notice: AuthNotice | null;
  suggestedUsername: string | null;
  onClearNotice: () => void;
  onLogin: (input: LoginInput) => Promise<void>;
  onRegister: (input: RegisterInput) => Promise<RegisterResult>;
}

type AuthMode = 'login' | 'register';

const MODES: Array<{ id: AuthMode; label: string }> = [
  { id: 'login', label: 'Sign In' },
  { id: 'register', label: 'Create Account' },
];

export function AuthScreen({
  notice,
  suggestedUsername,
  onClearNotice,
  onLogin,
  onRegister,
}: AuthScreenProps) {
  const [mode, setMode] = useState<AuthMode>('login');
  const [loginPrefill, setLoginPrefill] = useState(suggestedUsername ?? '');
  const [busy, setBusy] = useState(false);
  const headingRef = useRef<HTMLHeadingElement | null>(null);
  const tabRefs = useRef<Array<HTMLButtonElement | null>>([]);
  // Hosted web cookie builds keep the session across reloads, so the browser
  // preview note only applies to memory-only browser dev builds.
  const browserPreview = !isTauriRuntime() && !usesWebCookieSessions();
  const cookieMode = usesWebCookieSessions();
  const wide = useMediaQuery('(min-width: 768px)');

  // A provider-supplied username (e.g. after an account-created fallback) wins.
  useEffect(() => {
    if (suggestedUsername) setLoginPrefill(suggestedUsername);
  }, [suggestedUsername]);

  const showRegister = useCallback((): void => {
    if (busy) return;
    onClearNotice();
    setMode('register');
  }, [busy, onClearNotice]);

  const showLogin = useCallback((prefillUsername?: string): void => {
    if (prefillUsername !== undefined) setLoginPrefill(prefillUsername);
    setMode('login');
  }, []);

  function handleTabKeyDown(event: ReactKeyboardEvent<HTMLButtonElement>, index: number): void {
    if (busy) return;
    let nextIndex: number | null = null;
    if (event.key === 'ArrowRight' || event.key === 'ArrowDown') nextIndex = (index + 1) % MODES.length;
    else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') nextIndex = (index - 1 + MODES.length) % MODES.length;
    else if (event.key === 'Home') nextIndex = 0;
    else if (event.key === 'End') nextIndex = MODES.length - 1;
    if (nextIndex === null) return;
    event.preventDefault();
    const next = MODES[nextIndex];
    if (!next) return;
    if (next.id === 'register') showRegister();
    else showLogin();
    tabRefs.current[nextIndex]?.focus();
  }

  const activeTabId = mode === 'login' ? 'auth-tab-login' : 'auth-tab-register';

  return (
    <div className="auth-stage">
      <section className="auth-card" aria-labelledby={mode === 'login' ? 'login-title' : 'register-title'}>
        <header className="auth-card__head">
          <Wordmark size={wide ? 'lg' : 'md'} className="auth-card__brand" />
          <h1
            id={mode === 'login' ? 'login-title' : 'register-title'}
            className="auth-card__title"
            tabIndex={-1}
            ref={headingRef}
          >
            {mode === 'login' ? 'Welcome back' : 'Create your account'}
          </h1>
          <p className="auth-card__subtitle">
            {mode === 'login'
              ? 'Sign in to your communities and friends'
              : "Vimto is invite-only. You'll need a registration code to join."}
          </p>
        </header>

        <div className="auth-tabs" role="tablist" aria-label="Authentication mode">
          {MODES.map((item, index) => {
            const selected = mode === item.id;
            return (
              <button
                key={item.id}
                ref={(node) => {
                  tabRefs.current[index] = node;
                }}
                type="button"
                role="tab"
                id={item.id === 'login' ? 'auth-tab-login' : 'auth-tab-register'}
                aria-selected={selected}
                aria-controls="auth-panel"
                tabIndex={selected ? 0 : -1}
                disabled={busy}
                className={selected ? 'auth-tab auth-tab--active' : 'auth-tab'}
                onClick={item.id === 'register' ? showRegister : () => showLogin()}
                onKeyDown={(event) => handleTabKeyDown(event, index)}
              >
                {item.label}
              </button>
            );
          })}
        </div>

        <div
          className="auth-card__panel"
          id="auth-panel"
          role="tabpanel"
          aria-labelledby={activeTabId}
        >
          {mode === 'login' ? (
            <LoginForm
              key="login"
              notice={notice}
              initialUsername={loginPrefill}
              headingRef={headingRef}
              onLogin={onLogin}
              onClearNotice={onClearNotice}
              onBusyChange={setBusy}
            />
          ) : (
            <RegisterForm
              key="register"
              headingRef={headingRef}
              onRegister={onRegister}
              onSwitchToLogin={showLogin}
              onBusyChange={setBusy}
            />
          )}
        </div>

        {mode === 'login' ? (
          <p className="auth-switch">
            New to Vimto?{' '}
            <button type="button" className="link-button" disabled={busy} onClick={showRegister}>
              Create an account with a registration code.
            </button>
          </p>
        ) : (
          <p className="auth-switch">
            Already have an account?{' '}
            <button type="button" className="link-button" disabled={busy} onClick={() => showLogin()}>
              Sign In
            </button>
          </p>
        )}

        {cookieMode ? <SessionPersistenceNote persisted className="auth-card__note" /> : null}
      </section>

      <PwaInstallHint className="auth-pwa-hint" />

      {browserPreview ? (
        <p className="auth-devnote">
          <Icon name="info" size={14} />
          <span>Browser preview: sign-in works, but your session ends when you reload this page.</span>
        </p>
      ) : null}
    </div>
  );
}
