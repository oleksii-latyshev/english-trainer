import { describe, expect, it } from 'bun:test';
import type { LearningMemory } from '@/core/learning-memory';
import { dueKey, dueSummary, nextDueItem } from './index';

function memory(due: { phrases: number[]; mistakes: number[] }): LearningMemory {
  return {
    phrase_cards: [1, 2, 3].map((id) => ({ id, is_due: due.phrases.includes(id) })),
    mistakes: [10, 11].map((id) => ({ id, is_due: due.mistakes.includes(id) })),
    due_count: due.phrases.length + due.mistakes.length,
  } as unknown as LearningMemory;
}

describe('nextDueItem', () => {
  it('takes the first due phrase, then the first due mistake', () => {
    expect(nextDueItem(memory({ phrases: [2, 3], mistakes: [11] }), [])).toEqual({
      itemType: 'phrase',
      itemId: 2,
    });
    expect(nextDueItem(memory({ phrases: [], mistakes: [11] }), [])).toEqual({
      itemType: 'mistake',
      itemId: 11,
    });
  });

  it('skips what was already answered in this sitting', () => {
    const answered = [dueKey({ itemType: 'phrase', itemId: 2 })];
    expect(nextDueItem(memory({ phrases: [2, 3], mistakes: [] }), answered)).toEqual({
      itemType: 'phrase',
      itemId: 3,
    });
  });

  it('finds nothing when nothing is due', () => {
    expect(nextDueItem(memory({ phrases: [], mistakes: [] }), [])).toBeUndefined();
  });
});

describe('dueSummary', () => {
  it('counts in plain words', () => {
    expect(dueSummary(1)).toBe('1 phrase or mistake');
    expect(dueSummary(4)).toBe('4 phrases and mistakes');
  });
});
