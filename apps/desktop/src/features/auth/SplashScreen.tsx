// Splash / session restore state (A1) — Cordial Press.
// Measure-grid canvas; CordialSeal (md) with one 360 ms settle; Drop-tittle
// wordmark; Fraunces tagline; Azeret Mono status line + CordialMeasure tick
// loader (static three-tick pattern under reduced motion); footer folio.
// aria-busy unchanged. After 3.5 s a quiet stamped notice appears; the refresh
// request itself times out into the retryable restore-failed slip.

import { useEffect, useState } from 'react';
import { CordialDrop, CordialMeasure, CordialSeal } from '../../components/CordialMotifs';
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
        <CordialSeal size="md" className="splash__seal" />
        <div className="splash__brand">
          <Wordmark size="lg" as="h1" />
          <p className="splash__tagline">
            Private communication,
            <br />
            without the bloat.
          </p>
        </div>
        <div className="splash__status" role="status" aria-live="polite">
          <CordialMeasure animated />
          <span className="splash__status-text type-overline">Restoring your session…</span>
        </div>
        {slow ? <p className="splash__slow">Taking longer than expected…</p> : null}
        <p className="splash__folio type-overline">
          <CordialDrop className="splash__folio-drop" size={8} />
          Private cordial · Small circle · Est. 2026
        </p>
      </div>
    </main>
  );
}
