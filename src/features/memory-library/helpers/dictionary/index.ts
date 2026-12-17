import type { MemoryPhraseCard, MemoryPhraseOrigin } from '@/core/learning-memory';
import type { DictionaryFilter, DictionaryOrder, MemoryEntry } from '../../types';
import { calendarDaysBetween, isDueToday, startOfDay } from '../library-copy';

type PhraseOrigin = MemoryPhraseOrigin['origin'];

export type DayGroup = {
  readonly key: string;
  readonly title: string;
  readonly lessonPhrases: number;
  readonly entries: readonly MemoryEntry[];
};

export const FILTERS: readonly { value: DictionaryFilter; label: string }[] = [
  { value: 'all', label: 'All' },
  { value: 'phrase_of_the_day', label: 'Phrases of the day' },
  { value: 'saved', label: 'Saved by me' },
  { value: 'due', label: 'Due today' },
];

export const ORDERS: readonly { value: DictionaryOrder; label: string }[] = [
  { value: 'newest', label: 'Newest first' },
  { value: 'due', label: 'Due first' },
];

const SOURCE_LABELS: Readonly<Record<PhraseOrigin, string>> = {
  phrase_of_the_day: 'Phrase of the day',
  debrief: 'Debrief',
  other_app: 'Other app',
  check_in: 'Check-in',
};

const DAY_FORMAT = new Intl.DateTimeFormat('en-GB', {
  weekday: 'short',
  day: 'numeric',
  month: 'short',
});

export function sourceLabel(origin: PhraseOrigin): string {
  return SOURCE_LABELS[origin];
}

export function sourcesOf(card: MemoryPhraseCard): readonly PhraseOrigin[] {
  return [...new Set(card.origins.map((origin) => origin.origin))];
}

function isPhraseOfTheDay(card: MemoryPhraseCard): boolean {
  return card.origins.some((origin) => origin.origin === 'phrase_of_the_day');
}

function isSavedByLearner(card: MemoryPhraseCard): boolean {
  return (
    card.origins.length === 0 ||
    card.origins.some((origin) => origin.origin !== 'phrase_of_the_day')
  );
}

export function filterEntries(
  entries: readonly MemoryEntry[],
  filter: DictionaryFilter,
  now: number,
): readonly MemoryEntry[] {
  switch (filter) {
    case 'all':
      return entries;
    case 'phrase_of_the_day':
      return entries.filter((entry) => isPhraseOfTheDay(entry.card));
    case 'saved':
      return entries.filter((entry) => isSavedByLearner(entry.card));
    case 'due':
      return entries.filter((entry) =>
        isDueToday(entry.card.next_review_at, entry.card.status, now),
      );
  }
}

export function dayTitle(timestampMs: number, now: number): string {
  const days = calendarDaysBetween(timestampMs, now);
  if (days <= 0) return 'Today';
  if (days === 1) return 'Yesterday';
  return DAY_FORMAT.format(timestampMs).replace(',', '');
}

export function lessonLabel(lessonPhrases: number): string | null {
  if (lessonPhrases === 0) return null;
  return `Lesson · ${lessonPhrases} ${lessonPhrases === 1 ? 'phrase' : 'phrases'} of the day`;
}

export function groupByDay(entries: readonly MemoryEntry[], now: number): readonly DayGroup[] {
  const newest = [...entries].sort((a, b) => b.card.created_at - a.card.created_at);
  const groups = new Map<number, MemoryEntry[]>();
  for (const entry of newest) {
    const day = startOfDay(entry.card.created_at);
    groups.set(day, [...(groups.get(day) ?? []), entry]);
  }
  return [...groups].map(([day, dayEntries]) => ({
    key: String(day),
    title: dayTitle(day, now),
    lessonPhrases: dayEntries.filter((entry) => isPhraseOfTheDay(entry.card)).length,
    entries: dayEntries,
  }));
}

export function dueFirst(entries: readonly MemoryEntry[]): readonly MemoryEntry[] {
  return [...entries].sort((a, b) => a.card.next_review_at - b.card.next_review_at);
}

function lessonDayTitle(lessonDay: string, now: number): string {
  const [year, month, day] = lessonDay.split('-').map(Number);
  if (!year || !month || !day) return lessonDay;
  return dayTitle(new Date(year, month - 1, day).getTime(), now);
}

function placeOf(origin: MemoryPhraseOrigin, topic: string | undefined, now: number): string {
  switch (origin.origin) {
    case 'phrase_of_the_day':
      return origin.lesson_day
        ? `Lesson of the day, ${lessonDayTitle(origin.lesson_day, now)}`
        : 'Lesson of the day';
    case 'debrief':
      return topic ? `Debrief of “${topic}”` : 'A Debrief';
    case 'other_app':
      return 'Saved from another app';
    case 'check_in':
      return 'A check-in';
  }
}

export function whereMet(card: MemoryPhraseCard, now: number): readonly string[] {
  const topic = card.session_topic?.trim();
  const places = card.origins.map((origin) => placeOf(origin, topic, now));
  if (places.length > 0) return [...new Set(places)];
  if (topic) return [`Conversation “${topic}”`];
  return [card.session_id === null ? 'Saved by hand' : 'A conversation'];
}
