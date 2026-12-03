const DAY_MS = 86_400_000;
const WEEK_DAYS = 7;

function localDay(timestamp: number): number {
  const date = new Date(timestamp);
  return Date.UTC(date.getFullYear(), date.getMonth(), date.getDate());
}

export function dayName(timestamp: number, now: number = Date.now()): string {
  const daysAgo = Math.round((localDay(now) - localDay(timestamp)) / DAY_MS);
  if (daysAgo <= 0) return 'today';
  if (daysAgo === 1) return 'yesterday';
  const date = new Date(timestamp);
  if (daysAgo < WEEK_DAYS) return date.toLocaleDateString('en-US', { weekday: 'long' });
  return date.toLocaleDateString('en-US', { month: 'short', day: 'numeric' });
}
