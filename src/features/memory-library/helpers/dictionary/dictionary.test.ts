import { describe, expect, it } from 'bun:test';
import type { PhraseCardRecord } from '@/core/ipc';
import type { MemoryEntry } from '../../types';
import {
  dayTitle,
  dueFirst,
  filterEntries,
  groupByDay,
  lessonLabel,
  sourcesOf,
  whereMet,
} from './index';

const NOW = new Date(2026, 11, 17, 15, 0).getTime();

function at(daysAgo: number, hour = 9): number {
  return new Date(2026, 11, 17 - daysAgo, hour, 0).getTime();
}

const CARD: PhraseCardRecord = {
  id: 1,
  phrase: 'keep track of',
  kind: 'phrase',
  normalized_phrase: 'keep track of',
  meaning_or_note: '',
  session_id: null,
  sequence: null,
  created_at: at(0),
  last_reviewed_at: null,
  next_review_at: at(-3),
  interval_days: 1,
  ease_factor: 2.5,
  status: 'learning',
  is_due: false,
  times_used_on_own: 0,
  origins: [],
  translation: null,
};

function entry(card: Partial<PhraseCardRecord>): MemoryEntry {
  return { kind: 'phrase', card: { ...CARD, ...card } };
}

const LESSON = { origin: 'phrase_of_the_day' as const, lesson_day: '2026-12-16', added_at: 0 };
const DEBRIEF = { origin: 'debrief' as const, lesson_day: null, added_at: 0 };

describe('groupByDay', () => {
  it('groups by calendar day, newest first, and counts the lesson phrases', () => {
    const groups = groupByDay(
      [
        entry({ id: 1, created_at: at(1, 8), origins: [LESSON] }),
        entry({ id: 2, created_at: at(0) }),
        entry({ id: 3, created_at: at(1, 20), origins: [LESSON] }),
        entry({ id: 4, created_at: at(2), origins: [DEBRIEF] }),
      ],
      NOW,
    );
    expect(groups.map((group) => group.title)).toEqual(['Today', 'Yesterday', 'Tue 15 Dec']);
    expect(groups[1]?.entries.map((item) => item.card.id)).toEqual([3, 1]);
    expect(groups.map((group) => group.lessonPhrases)).toEqual([0, 2, 0]);
  });
});

describe('labels', () => {
  it('names the day and the lesson', () => {
    expect(dayTitle(at(0), NOW)).toBe('Today');
    expect(dayTitle(at(1), NOW)).toBe('Yesterday');
    expect(dayTitle(at(2), NOW)).toBe('Tue 15 Dec');
    expect(lessonLabel(0)).toBeNull();
    expect(lessonLabel(1)).toBe('Lesson · 1 phrase of the day');
    expect(lessonLabel(3)).toBe('Lesson · 3 phrases of the day');
  });

  it('keeps one chip per source', () => {
    expect(sourcesOf({ ...CARD, origins: [LESSON, DEBRIEF, LESSON] })).toEqual([
      'phrase_of_the_day',
      'debrief',
    ]);
  });

  it('says where the phrase was met', () => {
    expect(whereMet({ ...CARD, origins: [LESSON] }, NOW)).toEqual(['Lesson of the day, Yesterday']);
    expect(whereMet({ ...CARD, origins: [DEBRIEF], session_topic: 'Stand-up' }, NOW)).toEqual([
      'Debrief of “Stand-up”',
    ]);
    expect(whereMet({ ...CARD, session_id: 4, session_topic: 'Stand-up' }, NOW)).toEqual([
      'Conversation “Stand-up”',
    ]);
    expect(whereMet(CARD, NOW)).toEqual(['Saved by hand']);
  });
});

function ids(list: readonly MemoryEntry[]): number[] {
  return list.map((item) => item.card.id);
}

describe('filters and order', () => {
  const entries = [
    entry({ id: 1, origins: [LESSON], next_review_at: at(0) }),
    entry({ id: 2, origins: [DEBRIEF], next_review_at: at(-2) }),
    entry({ id: 3, origins: [], next_review_at: at(1) }),
    entry({ id: 4, origins: [LESSON, DEBRIEF], next_review_at: at(-5) }),
  ];

  it('splits phrases of the day from what the learner saved', () => {
    expect(ids(filterEntries(entries, 'all', NOW))).toEqual([1, 2, 3, 4]);
    expect(ids(filterEntries(entries, 'phrase_of_the_day', NOW))).toEqual([1, 4]);
    expect(ids(filterEntries(entries, 'saved', NOW))).toEqual([2, 3, 4]);
    expect(ids(filterEntries(entries, 'due', NOW))).toEqual([1, 3]);
  });

  it('sorts by next review', () => {
    expect(ids(dueFirst(entries))).toEqual([3, 1, 2, 4]);
  });
});
