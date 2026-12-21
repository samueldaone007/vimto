// Brand lockup: Drop-tittle wordmark + optional plain tagline copy.
// The tagline is never part of the wordmark itself; it is separate Fraunces
// (hero) or UI copy.

import { Wordmark, type WordmarkSize } from './Wordmark';

interface BrandProps {
  size?: WordmarkSize;
  wordmarkAs?: 'span' | 'h1';
  tagline?: boolean;
  /** Hero variant centers the lockup and sets the tagline in Fraunces display-sm. */
  hero?: boolean;
}

export function Brand({ size = 'md', wordmarkAs = 'span', tagline = false, hero = false }: BrandProps) {
  return (
    <div className={hero ? 'brand brand--hero' : 'brand'}>
      <Wordmark size={size} as={wordmarkAs} />
      {tagline ? <p className="brand__tagline">Private communication, without the bloat.</p> : null}
    </div>
  );
}
