// Auth screen shell (A2/A3) — Cordial Press two-leaf paste-up.
// Desktop >= 1024 px: ruled poster leaf (wordmark, stacked Fraunces tagline,
// Drop watermark, measure-grid + margin rule, folio) + overlapping invitation
// slip (432 px, 5 px hard print shadow, flat 4 px Cordial spine).
// Compact / Android < 1024 px: the poster collapses into a compact masthead
// above the slip stack. Login and Register swap in place; all behavior/copy is
// unchanged. The poster is decorative (aria-hidden); the slip heading is the
// page h1 and the slip is the form landmark.

import { useCallback, useEffect, useState } from 'react';
import { CordialDrop } from '../../components/CordialMotifs';
import { Icon } from '../../components/Icon';
import { Wordmark } from '../../components/Wordmark';
import { isTauriRuntime } from '../../lib/secure-store';
import { usesWebCookieSessions } from '../../lib/session-mode';
import type { LoginInput, RegisterInput } from '../../lib/auth-api';
import type { AuthNotice, RegisterResult } from './AuthProvider';
import { LoginForm } from './LoginForm';
import { RegisterForm } from './RegisterForm';

interface AuthScreenProps {
  notice: AuthNotice | null;
  suggestedUsername: string | null;
  onClearNotice: () => void;
  onLogin: (input: LoginInput) => Promise<void>;
  onRegister: (input: RegisterInput) => Promise<RegisterResult>;
}

type AuthMode = 'login' | 'register';

function AuthPoster() {
  return (
    <aside className="auth-poster" aria-hidden="true">
      <span className="auth-poster__rule" />
      <div className="auth-poster__inner">
        <div className="auth-poster__top">
          <Wordmark size="lg" />
          <p className="auth-poster__kicker type-overline">Cordial Press · Private cellar</p>
        </div>
        <div className="auth-poster__center">
          <p className="auth-poster__tagline">
            <span className="poster-line">Private</span>{' '}
            <span className="poster-line">communication,</span>
            <br className="poster-break" />{' '}
            <span className="poster-line">without the</span>{' '}
            <span className="poster-line">bloat.</span>
          </p>
        </div>
        <CordialDrop className="auth-poster__watermark" />
        <p className="auth-poster__folio type-overline">
          <CordialDrop className="auth-poster__folio-drop" size={16} />
          Private cordial · Small circle · Est. 2026
        </p>
      </div>
    </aside>
  );
}

export function AuthScreen({
  notice,
  suggestedUsername,
  onClearNotice,
  onLogin,
  onRegister,
}: AuthScreenProps) {
  const [mode, setMode] = useState<AuthMode>('login');
  const [loginPrefill, setLoginPrefill] = useState(suggestedUsername ?? '');
  // Hosted web cookie builds keep the session across reloads, so the browser
  // preview note only applies to memory-only browser dev builds.
  const browserPreview = !isTauriRuntime() && !usesWebCookieSessions();

  // A provider-supplied username (e.g. after an account-created fallback) wins.
  useEffect(() => {
    if (suggestedUsername) setLoginPrefill(suggestedUsername);
  }, [suggestedUsername]);

  const showRegister = useCallback((): void => {
    onClearNotice();
    setMode('register');
  }, [onClearNotice]);

  const showLogin = useCallback((prefillUsername?: string): void => {
    if (prefillUsername !== undefined) setLoginPrefill(prefillUsername);
    setMode('login');
  }, []);

  return (
    <div className="auth-stage">
      <div className="auth-pasteup">
        <AuthPoster />
        <section className="auth-slip" aria-labelledby={mode === 'login' ? 'login-title' : 'register-title'}>
          {mode === 'login' ? (
            <LoginForm
              key="login"
              notice={notice}
              initialUsername={loginPrefill}
              onLogin={onLogin}
              onClearNotice={onClearNotice}
              onSwitchToRegister={showRegister}
            />
          ) : (
            <RegisterForm key="register" onRegister={onRegister} onSwitchToLogin={showLogin} />
          )}
        </section>
      </div>
      {browserPreview ? (
        <p className="auth-devnote">
          <Icon name="info" size={14} />
          <span>Browser preview: sign-in works, but your session ends when you reload this page.</span>
        </p>
      ) : null}
    </div>
  );
}
