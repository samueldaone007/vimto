// DateDivider — Cordial Press ledger date rule (COMPONENTS.md §2.18):
// 1 px rule with an uppercase Azeret Mono day label (TODAY / YESTERDAY /
// 21 DEC 2026), full date in the accessible label and <time>.

const fullDateFormatter = new Intl.DateTimeFormat(undefined, {
  weekday: 'long',
  year: 'numeric',
  month: 'long',
  day: 'numeric',
});

export function localDateKey(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return 'invalid';
  return `${date.getFullYear()}-${date.getMonth()}-${date.getDate()}`;
}

function startOfLocalDay(date: Date): number {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
}

function dayLabel(date: Date, now: Date): string {
  const today = startOfLocalDay(now);
  const day = startOfLocalDay(date);
  const diffDays = Math.round((today - day) / 86_400_000);
  if (diffDays === 0) return 'Today';
  if (diffDays === 1) return 'Yesterday';
  const sameYear = date.getFullYear() === now.getFullYear();
  return new Intl.DateTimeFormat(undefined, {
    day: 'numeric',
    month: 'short',
    year: sameYear ? undefined : 'numeric',
  }).format(date);
}

export function DateDivider({ date }: { date: string }) {
  const parsed = new Date(date);
  const valid = !Number.isNaN(parsed.getTime());
  const now = new Date();
  const label = valid ? dayLabel(parsed, now) : '';
  const full = valid ? fullDateFormatter.format(parsed) : date;
  return (
    <div className="date-divider" role="separator" aria-label={`Messages from ${full}`}>
      <span className="date-divider__line" aria-hidden="true" />
      <time className="date-divider__label type-mono-sm" dateTime={date} title={full}>
        {label}
      </time>
      <span className="date-divider__line" aria-hidden="true" />
    </div>
  );
}
