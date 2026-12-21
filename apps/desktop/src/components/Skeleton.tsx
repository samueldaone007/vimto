// Loading skeletons — flat ledger lines, no shimmer, no rounded cards.
// Occupy roughly the final footprint so swapping in real content causes no jump.

export function SkeletonLine({ width, height = 12 }: { width?: string; height?: number }) {
  return <span className="skeleton" style={{ width: width ?? '100%', height }} aria-hidden="true" />;
}

export function ChannelListSkeleton() {
  return (
    <div className="skeleton-list" role="status" aria-live="polite">
      <span className="visually-hidden">Loading channels…</span>
      <div className="skeleton-list__group" aria-hidden="true">
        <SkeletonLine width="42%" height={10} />
        <SkeletonLine width="100%" height={2} />
      </div>
      {[0, 1, 2, 3, 4].map((index) => (
        <div key={index} className="skeleton-row" aria-hidden="true">
          <SkeletonLine width="18px" height={10} />
          <SkeletonLine width="18px" height={18} />
          <SkeletonLine width={`${68 - index * 7}%`} height={12} />
        </div>
      ))}
    </div>
  );
}

export function CommunityListSkeleton({ rows = 4 }: { rows?: number }) {
  return (
    <div className="skeleton-list" role="status" aria-live="polite">
      <span className="visually-hidden">Loading communities…</span>
      {Array.from({ length: rows }, (_, index) => (
        <div key={index} className="skeleton-row skeleton-row--tall" aria-hidden="true">
          <SkeletonLine width="22px" height={10} />
          <SkeletonLine width="36px" height={36} />
          <div className="skeleton-row__stack">
            <SkeletonLine width={`${56 - index * 6}%`} height={12} />
            <SkeletonLine width="34%" height={10} />
          </div>
        </div>
      ))}
    </div>
  );
}

export function ContentSkeleton() {
  return (
    <div className="skeleton-content" role="status" aria-live="polite">
      <span className="visually-hidden">Loading…</span>
      <span className="skeleton skeleton--seal" aria-hidden="true" />
      <SkeletonLine width="120px" height={10} />
      <SkeletonLine width="62%" height={22} />
      <SkeletonLine width="84%" height={12} />
      <SkeletonLine width="70%" height={12} />
    </div>
  );
}
