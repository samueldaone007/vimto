// Cordial Press signature motifs (docs/design/BRAND.md §3).
// Inline SVG only — exact geometry from the brand doc, currentColor fill,
// decorative by default (aria-hidden + focusable="false"). No icon font, no
// raster, no gradients, no rotation.

import type { CSSProperties } from 'react';

/** The one ownable mark: solid drop, slightly full belly, crisp point. Path kept verbatim. */
const DROP_PATH =
  'M12 1.75C12 1.75 5.2 8.85 5.2 14.2C5.2 18 8.25 21.1 12 21.1S18.8 18 18.8 14.2C18.8 8.85 12 1.75 12 1.75Z';

export interface CordialDropProps {
  /** Number → px; string → CSS length (e.g. 'var(--motif-drop-lg)'); omit to use the CSS class size. */
  size?: number | string;
  className?: string;
}

export function CordialDrop({ size, className }: CordialDropProps) {
  const style: CSSProperties | undefined =
    size === undefined
      ? undefined
      : {
          width: typeof size === 'number' ? `${size}px` : size,
          height: typeof size === 'number' ? `${size}px` : size,
        };
  return (
    <svg
      className={className ? `drop ${className}` : 'drop'}
      style={style}
      viewBox="0 0 24 24"
      width="24"
      height="24"
      aria-hidden="true"
      focusable="false"
    >
      <path fill="currentColor" d={DROP_PATH} />
    </svg>
  );
}

const MEASURE_XS = [1, 5.5, 10, 14.5, 19] as const;
const MEASURE_HEIGHTS = [6, 10, 14, 10, 6] as const;

export interface CordialMeasureProps {
  /** 0–5 active ticks filled from the centre outward (voice / level meters). */
  level?: number;
  /** Splash loader: ticks pulse in sequence (static three-tick pattern under reduced motion). */
  animated?: boolean;
  className?: string;
}

/**
 * CordialMeasure — five-tick measure (ticks 2 px wide, 3 px gaps, heights
 * 6/10/14/10/6, bottom-aligned, viewBox 22×16). Never a rating or progress bar.
 */
export function CordialMeasure({ level = 0, animated = false, className }: CordialMeasureProps) {
  const active = new Set<number>();
  if (level >= 1) active.add(2);
  if (level >= 2) {
    active.add(1);
    active.add(3);
  }
  if (level >= 4) {
    active.add(0);
    active.add(4);
  }

  return (
    <svg
      className={['measure', animated ? 'measure--animated' : '', className ?? ''].filter(Boolean).join(' ')}
      viewBox="0 0 22 16"
      width="22"
      height="16"
      aria-hidden="true"
      focusable="false"
    >
      {MEASURE_XS.map((x, index) => {
        const height = MEASURE_HEIGHTS[index] ?? 6;
        const isActive = active.has(index);
        return (
          <rect
            key={x}
            className={isActive ? 'measure__tick measure__tick--active' : 'measure__tick'}
            x={x}
            y={15 - height}
            width="2"
            height={height}
            rx="1"
            fill="currentColor"
            opacity={index >= 3 && !isActive ? 0.55 : undefined}
            style={animated ? { animationDelay: `${index * 140}ms` } : undefined}
          />
        );
      })}
    </svg>
  );
}

export interface CordialSealProps {
  size?: 'sm' | 'md' | 'lg';
  /** Defaults to true for md/lg, false for sm (drop only). */
  withTicks?: boolean;
  className?: string;
}

/**
 * CordialSeal — stamp-like circular seal: ink ring, inner rule, centred Drop at
 * 36% of the diameter, honey Measure below on md/lg, hard print shadow by size.
 * Purely decorative; used on Splash and as the membership leaf mark.
 */
export function CordialSeal({ size = 'md', withTicks, className }: CordialSealProps) {
  const showTicks = withTicks ?? size !== 'sm';
  return (
    <span className={['seal', `seal--${size}`, className ?? ''].filter(Boolean).join(' ')} aria-hidden="true">
      <CordialDrop className="seal__drop" />
      {showTicks ? <CordialMeasure className="seal__measure" /> : null}
    </span>
  );
}
