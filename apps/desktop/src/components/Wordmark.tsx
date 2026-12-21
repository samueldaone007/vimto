// Wordmark — Fraunces "Vımto" (dotless ı, U+0131) with the CordialDrop as the
// tittle over the ı. Accessible name is always "Vimto"; the dotless glyph and
// the Drop are decorative. Minimum size is 20 px so the tittle stays legible.

import { CordialDrop } from './CordialMotifs';

export type WordmarkSize = 'sm' | 'md' | 'lg';

export interface WordmarkProps {
  /** sm = 22 px (mobile masthead), md = 28 px (desktop header), lg = 38 px (auth poster / splash). */
  size?: WordmarkSize;
  /** `h1` when the wordmark is the page/app heading; otherwise a decorative image-like lockup. */
  as?: 'span' | 'h1';
  className?: string;
}

export function Wordmark({ size = 'md', as = 'span', className }: WordmarkProps) {
  const classes = ['wordmark', `wordmark--${size}`, className ?? ''].filter(Boolean).join(' ');
  const glyphs = (
    <>
      <span aria-hidden="true">V</span>
      <span className="wordmark__i" aria-hidden="true">
        ı
        <CordialDrop className="wordmark__tittle" />
      </span>
      <span aria-hidden="true">mto</span>
    </>
  );

  if (as === 'h1') {
    return (
      <h1 className={classes} aria-label="Vimto">
        {glyphs}
      </h1>
    );
  }

  return (
    <span className={classes} role="img" aria-label="Vimto">
      {glyphs}
    </span>
  );
}
