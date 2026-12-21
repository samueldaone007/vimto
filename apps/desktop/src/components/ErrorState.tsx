// ErrorState — quiet error / offline card with an icon label, heading, body
// and a retry button. Tone is carried by the label and icon, never colour alone.

import { Button } from './Button';
import { Icon } from './Icon';

export interface ErrorStateProps {
  overline?: string;
  title: string;
  body?: string;
  tone?: 'error' | 'neutral';
  onRetry?: () => void;
  retryLabel?: string;
  retrying?: boolean;
  headingLevel?: 2 | 3;
  className?: string;
}

export function ErrorState({
  overline,
  title,
  body,
  tone = 'error',
  onRetry,
  retryLabel = 'Try again',
  retrying = false,
  headingLevel = 2,
  className,
}: ErrorStateProps) {
  const HeadingTag = headingLevel === 2 ? 'h2' : 'h3';
  const resolvedLabel = overline ?? (tone === 'error' ? 'Error' : 'Offline');
  return (
    <div
      className={['error-state', `error-state--${tone}`, className ?? ''].filter(Boolean).join(' ')}
      role="alert"
    >
      <p className="error-state__label">
        <Icon name={tone === 'error' ? 'triangle-alert' : 'wifi-off'} size={16} />
        {resolvedLabel}
      </p>
      <HeadingTag className="error-state__title">{title}</HeadingTag>
      {body ? <p className="error-state__body">{body}</p> : null}
      {onRetry ? (
        <div className="error-state__actions">
          <Button
            type="button"
            variant="secondary"
            size="md"
            iconLeft="rotate-cw"
            loading={retrying}
            loadingLabel="Trying again…"
            onClick={onRetry}
          >
            {retryLabel}
          </Button>
        </div>
      ) : null}
    </div>
  );
}
