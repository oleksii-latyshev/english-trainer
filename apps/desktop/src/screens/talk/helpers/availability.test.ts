import { describe, expect, it } from 'bun:test';
import type { SessionDetails } from '@/core/practice-session';
import { canTypeWord } from './availability';

const SESSION = {
  practiceMode: 'voice',
  practicePhase: 'speaking',
  question: 'How was your weekend?',
} as SessionDetails;

describe('type a word', () => {
  it('is offered while the learner has the turn or Eva is speaking', () => {
    for (const turn of [
      'idle',
      'auto-listen',
      'listening',
      'speaking',
      'paused',
      'error',
    ] as const) {
      expect(canTypeWord(SESSION, turn, false)).toBe(true);
    }
  });

  it('waits while an answer is on its way or something else holds the turn', () => {
    for (const turn of ['thinking', 'transcribing', 'review'] as const) {
      expect(canTypeWord(SESSION, turn, false)).toBe(false);
    }
    expect(canTypeWord(SESSION, 'idle', true)).toBe(false);
  });
});
