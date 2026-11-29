import type { RetellPrompt } from '@/core/ipc';

const DAY_MS = 86_400_000;
const WEEK_DAYS = 7;

function localDay(timestamp: number): number {
  const date = new Date(timestamp);
  return Date.UTC(date.getFullYear(), date.getMonth(), date.getDate());
}

function whenLabel(answeredAt: number, now: number): string {
  const daysAgo = Math.round((localDay(now) - localDay(answeredAt)) / DAY_MS);
  if (daysAgo <= 0) return 'today';
  if (daysAgo === 1) return 'yesterday';
  const date = new Date(answeredAt);
  if (daysAgo < WEEK_DAYS) return `on ${date.toLocaleDateString('en-US', { weekday: 'long' })}`;
  return `on ${date.toLocaleDateString('en-US', { month: 'short', day: 'numeric' })}`;
}

export function promptSourceLabel(
  source: RetellPrompt['source'],
  now: number = Date.now(),
): string {
  if (source.kind === 'conversation') {
    return `From your conversation ${whenLabel(source.answered_at, now)}`;
  }
  if (source.kind === 'profile') return 'From your profile';
  return "From Eva's list";
}
