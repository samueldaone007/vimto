import { useCallback, useEffect, useState } from 'react';
import { API_BASE_URL, getHealth, type HealthResponse } from './lib/api';

type ConnectionStatus = 'checking' | 'connected' | 'unreachable';

type ConnectionState =
  | { status: 'checking' }
  | { status: 'connected'; health: HealthResponse }
  | { status: 'unreachable'; message: string };

function StatusIcon({ status }: { status: ConnectionStatus }) {
  const shared = {
    width: 20,
    height: 20,
    viewBox: '0 0 24 24',
    fill: 'none',
    stroke: 'currentColor',
    strokeWidth: 1.75,
    strokeLinecap: 'round' as const,
    strokeLinejoin: 'round' as const,
    'aria-hidden': true,
    focusable: false,
  };

  if (status === 'connected') {
    // Lucide "Check"
    return (
      <svg {...shared}>
        <path d="M20 6 9 17l-5-5" />
      </svg>
    );
  }

  if (status === 'unreachable') {
    // Lucide "TriangleAlert"
    return (
      <svg {...shared}>
        <path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3" />
        <path d="M12 9v4" />
        <path d="M12 17h.01" />
      </svg>
    );
  }

  // Lucide "LoaderCircle" (static: no decorative looping motion)
  return (
    <svg {...shared}>
      <path d="M21 12a9 9 0 1 1-6.219-8.56" />
    </svg>
  );
}

export default function App() {
  const [connection, setConnection] = useState<ConnectionState>({ status: 'checking' });
  const [attempt, setAttempt] = useState(0);

  const retry = useCallback(() => {
    setAttempt((current) => current + 1);
  }, []);

  useEffect(() => {
    let cancelled = false;
    setConnection({ status: 'checking' });

    getHealth()
      .then((health) => {
        if (!cancelled) {
          setConnection({ status: 'connected', health });
        }
      })
      .catch((error: unknown) => {
        if (!cancelled) {
          setConnection({
            status: 'unreachable',
            message: error instanceof Error ? error.message : 'Unknown error',
          });
        }
      });

    return () => {
      cancelled = true;
    };
  }, [attempt]);

  const isChecking = connection.status === 'checking';

  return (
    <div className="app">
      <main className="app__main">
        <header className="brand">
          <span className="brand__mark" aria-hidden="true">
            V
          </span>
          <div className="brand__text">
            <h1 className="brand__wordmark">Vimto</h1>
            <p className="brand__tagline">Private communication, without the bloat.</p>
          </div>
        </header>

        <section className="card" aria-labelledby="connection-title">
          <h2 id="connection-title" className="card__title">
            Backend connection
          </h2>

          <div className={`status status--${connection.status}`} role="status" aria-live="polite">
            <span className="status__icon">
              <StatusIcon status={connection.status} />
            </span>

            <div className="status__body">
              {connection.status === 'checking' && (
                <>
                  <p className="status__label">Checking…</p>
                  <p className="status__detail">
                    Contacting <code>{API_BASE_URL}</code>
                  </p>
                </>
              )}

              {connection.status === 'connected' && (
                <>
                  <p className="status__label">Connected</p>
                  <p className="status__detail">
                    {connection.health.application} v{connection.health.version} is{' '}
                    {connection.health.status}.
                  </p>
                </>
              )}

              {connection.status === 'unreachable' && (
                <>
                  <p className="status__label">Unreachable</p>
                  <p className="status__detail">
                    Could not reach <code>{API_BASE_URL}</code>
                  </p>
                  <p className="status__detail status__detail--error">{connection.message}</p>
                  <p className="status__detail">
                    Make sure the backend is running and that <code>VITE_API_URL</code> points to it,
                    then retry.
                  </p>
                </>
              )}
            </div>
          </div>

          <div className="card__actions">
            <button type="button" className="button button--primary" onClick={retry} disabled={isChecking}>
              Retry
            </button>
          </div>
        </section>

        <p className="footnote">Phase 0 preview — accounts and chat aren’t available yet.</p>
      </main>
    </div>
  );
}
