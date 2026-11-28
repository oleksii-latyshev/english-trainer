import { describe, expect, test } from 'bun:test';
import { announcement, countdownLabel, RULES_LINE, roundLabel, roundLimitMs } from './index';

describe('round plan', () => {
  test('the rounds last 4, 3 and 2 minutes', () => {
    expect([1, 2, 3].map((round) => roundLimitMs(round as 1 | 2 | 3))).toEqual([
      240_000, 180_000, 120_000,
    ]);
  });

  test('the first announcement gives the prompt and the rules in one go', () => {
    expect(announcement(1, 'Tell me about a bug.')).toBe(`Tell me about a bug. ${RULES_LINE}`);
  });

  test('between rounds Eva says only how long the next one is', () => {
    expect(announcement(2, 'ignored')).toBe('Again, in 3 minutes.');
    expect(announcement(3, 'ignored')).toBe('Last time, in 2 minutes.');
  });

  test('the countdown shows minutes and seconds and rounds a part second up', () => {
    expect(countdownLabel(240_000)).toBe('4:00');
    expect(countdownLabel(179_100)).toBe('3:00');
    expect(countdownLabel(59_000)).toBe('0:59');
    expect(countdownLabel(-5)).toBe('0:00');
  });

  test('a round is labelled by its place', () => {
    expect(roundLabel(2)).toBe('Round 2 of 3');
  });
});
