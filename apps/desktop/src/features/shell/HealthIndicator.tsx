// Colophon health line — small, secondary backend status in the shell footer.
// Renders as Azeret Mono "Server: checking…" / "Server: connected" + app/version
// / "Server: unreachable" + Retry. Tonal icon + text (never colour alone), never
// a primary CTA, never blocks reaching Login/Register. No Drop here.

import { useCallback, useEffect, useState } from 'react';
import { API_BASE_URL, getHealth, type HealthResponse } from '../../lib/api';
import { Icon } from '../../components/Icon';

type HealthState =
  | { status: 'checking' }
  | { status: 'connected'; health: HealthResponse }
  | { status: 'unreachable'; detail: string };

export function HealthIndicator() {
  const [state, setState] = useState<HealthState>({ status: 'checking' });
  const [attempt, setAttempt] = useState(0);

  const retry = useCallback((): void => {
    setAttempt((current) => current + 1);
  }, []);

  useEffect(() => {
    let cancelled = false;
    setState({ status: 'checking' });

    getHealth().then(
      (health) => {
        if (!cancelled) setState({ status: 'connected', health });
      },
      (error: unknown) => {
        if (!cancelled) {
          setState({
            status: 'unreachable',
            detail: error instanceof Error ? error.message : 'Unknown error',
          });
        }
      },
    );

    return () => {
      cancelled = true;
    };
  }, [attempt]);

  const icon =
    state.status === 'connected' ? 'check' : state.status === 'checking' ? 'loader-circle' : 'triangle-alert';
  const title =
    state.status === 'unreachable'
      ? `${state.detail} (${API_BASE_URL})`
      : `Backend: ${API_BASE_URL}`;

  return (
    <div className={`health health--${state.status}`} role="status" aria-live="polite" title={title}>
      <span className="health__icon">
        <Icon name={icon} size={16} className={state.status === 'checking' ? 'spinner' : undefined} />
      </span>
      {state.status === 'checking' ? <span className="health__label">Server: checking…</span> : null}
      {state.status === 'connected' ? (
        <>
          <span className="health__label">Server: connected</span>
          <span className="health__detail">
            {state.health.application} v{state.health.version}
          </span>
        </>
      ) : null}
      {state.status === 'unreachable' ? (
        <>
          <span className="health__label">Server: unreachable</span>
          <button type="button" className="health__retry" onClick={retry}>
            Retry
          </button>
          <span className="visually-hidden">{state.detail}</span>
        </>
      ) : null}
    </div>
  );
}
