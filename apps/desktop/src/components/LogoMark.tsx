// Meet V mark — two round-capped strokes meeting in a V inside a rounded tile.
// Theme-aware through --logo-* tokens (dark charcoal tile on dark, cream tile on
// light). Stroke widths scale by size per DESIGN_TOKENS §3.3:
//   92 px → tile 2 / V 13, 48 px → 3 / 14, 32 px → 3 / 15, 20 px → 4 / 16.

export type LogoMarkSize = 'xs' | 'sm' | 'md' | 'lg' | number;

export interface LogoMarkProps {
  size?: LogoMarkSize;
  className?: string;
  /** Accessible name; omit when the mark sits next to a visible wordmark. */
  title?: string;
}

const SIZE_MAP: Record<Exclude<LogoMarkSize, number>, number> = {
  xs: 20,
  sm: 32,
  md: 48,
  lg: 92,
};

export function logoMarkPixels(size: LogoMarkSize): number {
  return typeof size === 'number' ? size : SIZE_MAP[size];
}

function strokeWidths(px: number): { tile: number; v: number } {
  if (px >= 92) return { tile: 2, v: 13 };
  if (px >= 48) return { tile: 3, v: 14 };
  if (px >= 32) return { tile: 3, v: 15 };
  return { tile: 4, v: 16 };
}

export function LogoMark({ size = 'md', className, title }: LogoMarkProps) {
  const px = logoMarkPixels(size);
  const stroke = strokeWidths(px);
  return (
    <svg
      className={['logo-mark', className].filter(Boolean).join(' ')}
      width={px}
      height={px}
      viewBox="0 0 100 100"
      fill="none"
      role={title ? 'img' : undefined}
      aria-label={title}
      aria-hidden={title ? undefined : true}
      focusable="false"
    >
      <rect
        x="2"
        y="2"
        width="96"
        height="96"
        rx="24"
        fill="var(--logo-tile-bg)"
        stroke="var(--logo-tile-stroke)"
        strokeWidth={stroke.tile}
      />
      <path
        d="M27 27 L50 74"
        fill="none"
        stroke="var(--logo-stroke-left)"
        strokeWidth={stroke.v}
        strokeLinecap="round"
      />
      <path
        d="M73 27 L50 74"
        fill="none"
        stroke="var(--logo-stroke-right)"
        strokeWidth={stroke.v}
        strokeLinecap="round"
      />
    </svg>
  );
}
