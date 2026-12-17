import { describe, expect, it } from 'bun:test';
import type { PhraseCardRecord } from '@/core/ipc';
import { gapLabel, isDueToday, kindLabel, nextReviewLabel, statusLabel } from './index';

const NOW = new Date(2026, 9, 7, 15, 30).getTime();
function day(offset: number): number {
  return new Date(2026, 9, 7 - offset, 9, 0).getTime();
}
function inDays(offset: number): number {
  return new Date(2026, 9, 7 + offset, 8, 0).getTime();
}

const phrase: PhraseCardRecord = {
  id: 1,
  phrase: 'bring them into one format',
  kind: 'phrase',
  normalized_phrase: 'bring them into one format',
  meaning_or_note: 'we had to make all data same',
  session_id: 4,
  sequence: 2,
  created_at: day(3),
  last_reviewed_at: null,
  next_review_at: 2000,
  interval_days: 1,
  ease_factor: 2.5,
  status: 'new',
  is_due: false,
  times_used_on_own: 0,
  origins: [],
  translation: null,
};

describe('library copy', () => {
  it('names the next review in calendar days', () => {
    expect(nextReviewLabel(day(2), 'learning', NOW)).toBe('Today');
    expect(nextReviewLabel(inDays(0), 'learning', NOW)).toBe('Today');
    expect(nextReviewLabel(inDays(1), 'learning', NOW)).toBe('Tomorrow');
    expect(nextReviewLabel(inDays(12), 'stable', NOW)).toBe('In 12 days');
    expect(nextReviewLabel(inDays(3), 'archived', NOW)).toBe('Archived');
  });

  it('marks only an unarchived item that is due today', () => {
    expect(isDueToday(day(1), 'new', NOW)).toBe(true);
    expect(isDueToday(inDays(1), 'new', NOW)).toBe(false);
    expect(isDueToday(day(1), 'archived', NOW)).toBe(false);
  });

  it('writes the gap between reviews', () => {
    expect(gapLabel(1)).toBe('1 day');
    expect(gapLabel(14)).toBe('14 days');
  });

  it('labels every status', () => {
    expect(statusLabel('new')).toBe('New');
    expect(statusLabel('stable')).toBe('Stable');
    expect(statusLabel('archived')).toBe('Archived');
  });
});

describe('kindLabel', () => {
  it('names the kind of each phrase', () => {
    function entry(kind: PhraseCardRecord['kind']) {
      return { kind: 'phrase' as const, card: { ...phrase, kind } };
    }
    expect(kindLabel(entry('phrase'))).toBe('Phrase');
    expect(kindLabel(entry('phrasal_verb'))).toBe('Phrasal verb');
    expect(kindLabel(entry('linking_phrase'))).toBe('Linking phrase');
    expect(kindLabel(entry('pattern'))).toBe('Pattern');
  });
});
