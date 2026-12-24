import { describe, expect, it } from 'bun:test';
import type { CrutchProgress } from '../../types';
import { crutchCalmLine, crutchStatus } from '.';

const active: CrutchProgress = {
  phrase: 'when we speak about',
  replacement: 'on the topic of',
  per_100_words: [3.1, 2.4],
  is_done: false,
  done_on: null,
  calm_conversations: 1,
  calm_needed: 3,
};

describe('crutchStatus', () => {
  it('marks the active phrase as this week', () => {
    expect(crutchStatus(active)).toBe('This week');
  });

  it('names the day a phrase was dropped', () => {
    expect(crutchStatus({ ...active, is_done: true, done_on: '2026-12-03' })).toBe('Done 3 Dec');
  });
});

describe('crutchCalmLine', () => {
  it('counts the calm conversations of the active phrase', () => {
    expect(crutchCalmLine(active)).toBe(
      '1 of 3 calm conversations so far. Instead: on the topic of.',
    );
  });

  it('has no line once the phrase is done', () => {
    expect(crutchCalmLine({ ...active, is_done: true, done_on: '2026-12-03' })).toBeNull();
  });
});
