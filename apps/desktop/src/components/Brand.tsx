// Brand lockup: Meet V mark + Instrument Sans wordmark + optional tagline copy.

import { Wordmark, type WordmarkSize } from './Wordmark';

interface BrandProps {
  size?: WordmarkSize;
  wordmarkAs?: 'span' | 'h1';
  tagline?: boolean;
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
