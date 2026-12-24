import { describe, expect, it } from 'bun:test';
import type { SayBetterResult } from '@/core/say-better';
import { actionLabel, cardKey, progressLabel, resultNote, tallyLine } from '.';

function result(over: Partial<SayBetterResult>): SayBetterResult {
  return {
    passed: true,
    left_queue: false,
    comes_back_in_days: 3,
    comparison: {
      turn_sequence: 1,
      original_transcript: '',
      retry_transcript: '',
      target: '',
      words_to_take: [],
      corrections: [],
    },
    ...over,
  };
}

describe('run copy', () => {
  it('keys a card by session and answer', () => {
    expect(cardKey({ sessionId: 4, sequence: 2 })).toBe('4:2');
  });

  it('counts positions from one', () => {
    expect(progressLabel(0, 5)).toBe('1 of 5');
  });

  it('says when a card comes back', () => {
    expect(resultNote(result({}))).toBe('You said it. This one comes back in 3 days.');
    expect(resultNote(result({ passed: false, comes_back_in_days: 1 }))).toBe(
      'Not all of it yet. This one comes back tomorrow.',
    );
    expect(resultNote(result({ left_queue: true, comes_back_in_days: null }))).toBe(
      'You said it twice. This one is yours now.',
    );
  });

  it('sums up the run', () => {
    expect(tallyLine(2, 2)).toBe('You said all of them better.');
    expect(tallyLine(1, 3)).toBe('You said 1 of 3 better.');
    expect(tallyLine(0, 3)).toBe('None this time. They come back soon.');
    expect(tallyLine(0, 0)).toBe('You did not say any answer this time.');
  });

  it('shows the due count on the action', () => {
    expect(actionLabel(0)).toBe('Say it better');
    expect(actionLabel(3)).toBe('Say it better (3)');
  });
});
