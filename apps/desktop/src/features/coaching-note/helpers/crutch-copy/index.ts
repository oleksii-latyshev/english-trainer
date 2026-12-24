import { shortDate } from '@/shared/helpers/short-date';
import type { CrutchCard } from '../../types';

const COUNT_WORDS = ['no', 'one', 'two', 'three', 'four', 'five'] as const;

export function usesLine(inSession: number): string {
  if (inSession === 0) return 'Not once today';
  return inSession === 1 ? 'Once today' : `${inSession} times today`;
}

export function trendLine(trend: readonly number[]): string | null {
  if (trend.length < 2) return null;
  const talks = COUNT_WORDS[trend.length] ?? String(trend.length);
  return `${trend.join(' → ')} in your last ${talks} talks`;
}

export function sinceLine(since: string): string {
  return `since ${shortDate(since)}`;
}

export function calmLine(
  card: Pick<CrutchCard, 'in_session' | 'calm_conversations' | 'calm_needed' | 'is_done'>,
): string | null {
  if (card.is_done) return 'Done. You dropped it.';
  if (card.in_session > 1) return null;
  const left = Math.max(card.calm_needed - card.calm_conversations, 1);
  const rest = `${left} more ${left === 1 ? 'conversation' : 'conversations'} like this and it is done.`;
  return card.in_session === 0 ? `Not once today — ${rest}` : `Once today — ${rest}`;
}
