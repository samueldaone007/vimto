// ErrorState — printed error/offline slip (COMPONENTS.md §2.27): 1.5 px ink
// or danger outline, 2 px hard print shadow, mono overline, heading, body and
// a "Try again" stamp. Never uses the Cordial Drop or Cordial red.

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
  const resolvedOverline = overline ?? (tone === 'error' ? 'Error' : 'Offline');
  return (
    <div
      className={['error-slip', `error-slip--${tone}`, className ?? ''].filter(Boolean).join(' ')}
      role="alert"
    >
      <p className="error-slip__overline type-overline">
        <Icon name={tone === 'error' ? 'triangle-alert' : 'wifi-off'} size={16} />
        {resolvedOverline}
      </p>
      <HeadingTag className="error-slip__title">{title}</HeadingTag>
      {body ? <p className="error-slip__body">{body}</p> : null}
      {onRetry ? (
        <div className="error-slip__actions">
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
