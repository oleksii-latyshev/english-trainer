import type { LearningStatus, PhraseKind } from '@/core/ipc';
import type { MemoryEntry } from '../../types';

const MS_PER_DAY = 24 * 60 * 60 * 1000;

export function startOfDay(timestampMs: number): number {
  const day = new Date(timestampMs);
  return new Date(day.getFullYear(), day.getMonth(), day.getDate()).getTime();
}

export function calendarDaysBetween(fromMs: number, toMs: number): number {
  return Math.round((startOfDay(toMs) - startOfDay(fromMs)) / MS_PER_DAY);
}

function capitalise(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

export function statusLabel(status: LearningStatus): string {
  return capitalise(status);
}

const PHRASE_KIND_LABELS: Readonly<Record<PhraseKind, string>> = {
  phrase: 'Phrase',
  phrasal_verb: 'Phrasal verb',
  linking_phrase: 'Linking phrase',
  pattern: 'Pattern',
};

export function kindLabel(entry: MemoryEntry): string {
  return PHRASE_KIND_LABELS[entry.card.kind];
}

export function nextReviewLabel(nextReviewAt: number, status: LearningStatus, now: number): string {
  if (status === 'archived') return 'Archived';
  const days = calendarDaysBetween(now, nextReviewAt);
  if (days <= 0) return 'Today';
  if (days === 1) return 'Tomorrow';
  return `In ${days} days`;
}

export function isDueToday(nextReviewAt: number, status: LearningStatus, now: number): boolean {
  return status !== 'archived' && calendarDaysBetween(now, nextReviewAt) <= 0;
}

export function gapLabel(intervalDays: number): string {
  return intervalDays === 1 ? '1 day' : `${intervalDays} days`;
}
