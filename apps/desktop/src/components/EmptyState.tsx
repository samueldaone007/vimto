// EmptyState — quiet centered card for empty lists, channels, and screens.
// Body copy is normative; actions stay primary / ghost buttons.

import { Button } from './Button';
import type { IconName } from './Icon';

interface EmptyAction {
  label: string;
  onClick: () => void;
  iconLeft?: IconName;
}

export interface EmptyStateProps {
  title: string;
  body: string;
  primaryAction?: EmptyAction;
  secondaryAction?: EmptyAction;
  headingLevel?: 2 | 3 | 4;
  className?: string;
}

export function EmptyState({
  title,
  body,
  primaryAction,
  secondaryAction,
  headingLevel = 2,
  className,
}: EmptyStateProps) {
  const HeadingTag = `h${headingLevel}` as 'h2' | 'h3' | 'h4';
  return (
    <section className={['empty-state', className ?? ''].filter(Boolean).join(' ')} aria-labelledby="empty-state-title">
      <HeadingTag id="empty-state-title" className="empty-state__title">
        {title}
      </HeadingTag>
      <p className="empty-state__body">{body}</p>
      {primaryAction || secondaryAction ? (
        <div className="empty-state__actions">
          {primaryAction ? (
            <Button
              type="button"
              variant="primary"
              size="md"
              iconLeft={primaryAction.iconLeft}
              onClick={primaryAction.onClick}
            >
              {primaryAction.label}
            </Button>
          ) : null}
          {secondaryAction ? (
            <Button
              type="button"
              variant="ghost"
              size="md"
              iconLeft={secondaryAction.iconLeft}
              onClick={secondaryAction.onClick}
            >
              {secondaryAction.label}
            </Button>
          ) : null}
        </div>
      ) : null}
    </section>
  );
}
