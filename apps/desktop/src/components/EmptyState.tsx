// EmptyState — printed Cordial Press empty plate (COMPONENTS.md §2.26):
// CordialSeal + optional mono folio + Fraunces display-sm heading + UI body +
// stamp actions. Copy is normative from UX_SPEC §6.3.

import { Button } from './Button';
import { CordialDrop, CordialSeal } from './CordialMotifs';
import type { IconName } from './Icon';

interface EmptyAction {
  label: string;
  onClick: () => void;
  iconLeft?: IconName;
}

export interface EmptyStateProps {
  folio?: string;
  title: string;
  body: string;
  primaryAction?: EmptyAction;
  secondaryAction?: EmptyAction;
  headingLevel?: 2 | 3 | 4;
  sealSize?: 'md' | 'lg';
  className?: string;
}

export function EmptyState({
  folio,
  title,
  body,
  primaryAction,
  secondaryAction,
  headingLevel = 2,
  sealSize = 'md',
  className,
}: EmptyStateProps) {
  const HeadingTag = `h${headingLevel}` as 'h2' | 'h3' | 'h4';
  return (
    <section className={['empty-state', className ?? ''].filter(Boolean).join(' ')} aria-labelledby="empty-state-title">
      <CordialSeal size={sealSize} />
      {folio ? (
        <p className="empty-state__folio type-overline" aria-hidden="true">
          <CordialDrop className="empty-state__folio-drop" size={16} />
          {folio}
        </p>
      ) : null}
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
