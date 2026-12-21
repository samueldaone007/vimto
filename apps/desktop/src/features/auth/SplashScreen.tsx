// Splash / session restore state. Quiet canvas with the Vimto lockup, a
// tagline, and an indeterminate spinner written as a polite status line.
// After 3.5 s a quiet notice appears; the refresh request itself times out
// into the retryable restore-failed screen.

import { useEffect, useState } from 'react';
import { Wordmark } from '../../components/Wordmark';

export function SplashScreen() {
  const [slow, setSlow] = useState(false);

  useEffect(() => {
    const timer = window.setTimeout(() => setSlow(true), 3500);
    return () => window.clearTimeout(timer);
  }, []);

  return (
    <main className="splash" aria-busy="true">
      <div className="splash__inner">
        <Wordmark size="lg" as="h1" />
        <p className="splash__tagline">Private communication, without the bloat.</p>
        <div className="splash__status" role="status" aria-live="polite">
          <span className="spinner splash__spinner" aria-hidden="true" />
          <span className="splash__status-text">Restoring your session…</span>
        </div>
        {slow ? <p className="splash__slow">Taking longer than expected…</p> : null}
      </div>
    </main>
  );
}
