// Vimto wordmark — Meet V tile mark + "Vimto" in Instrument Sans 800 with
// tight tracking. Accessible name is always "Vimto"; the mark and lettering
// are decorative when composed together.
// Sizes: sm = 20 px mark + 15 px text (sidebar footer), md = 32 px mark +
// 26 px text (compact bar/mobile), lg = 48 px mark + 34 px text (auth/hero).

import { LogoMark, type LogoMarkSize } from './LogoMark';

export type WordmarkSize = 'sm' | 'md' | 'lg';
export type WordmarkVariant = 'lockup' | 'icon' | 'text';

export interface WordmarkProps {
  size?: WordmarkSize;
  /** `h1` when the wordmark is the page/app heading; otherwise a span. */
  as?: 'span' | 'h1';
  /** lockup = mark + wordmark, icon = mark only, text = wordmark only. */
  variant?: WordmarkVariant;
  className?: string;
}

const MARK_SIZE: Record<WordmarkSize, LogoMarkSize> = { sm: 'xs', md: 'sm', lg: 'md' };

export function Wordmark({ size = 'md', as = 'span', variant = 'lockup', className }: WordmarkProps) {
  const classes = ['wordmark', `wordmark--${size}`, `wordmark--${variant}`, className ?? '']
    .filter(Boolean)
    .join(' ');

  const content = (
    <>
      {variant !== 'text' ? <LogoMark size={MARK_SIZE[size]} className="wordmark__mark" /> : null}
      {variant !== 'icon' ? <span className="wordmark__text">Vimto</span> : null}
    </>
  );

  if (as === 'h1') {
    return (
      <h1 className={classes} aria-label="Vimto">
        {content}
      </h1>
    );
  }

  return (
    <span className={classes} role="img" aria-label="Vimto">
      {content}
    </span>
  );
}
