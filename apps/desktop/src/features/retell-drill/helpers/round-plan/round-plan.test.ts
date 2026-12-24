import { describe, expect, test } from 'bun:test';
import {
  announcement,
  countdownLabel,
  lessonPlan,
  RULES_LINE,
  roundLabel,
  roundLimitMs,
  rounds,
  STANDARD_PLAN,
} from './index';

describe('standard round plan', () => {
  test('the rounds last 4, 3 and 2 minutes', () => {
    expect(rounds(STANDARD_PLAN).map((round) => roundLimitMs(STANDARD_PLAN, round))).toEqual([
      240_000, 180_000, 120_000,
    ]);
  });

  test('the first announcement gives the prompt and the rules in one go', () => {
    expect(announcement(STANDARD_PLAN, 1, 'Tell me about a bug.')).toBe(
      `Tell me about a bug. ${RULES_LINE}`,
    );
  });

  test('between rounds Eva says only how long the next one is', () => {
    expect(announcement(STANDARD_PLAN, 2, 'ignored')).toBe('Again, in 3 minutes.');
    expect(announcement(STANDARD_PLAN, 3, 'ignored')).toBe('Last time, in 2 minutes.');
  });

  test('a round is labelled by its place', () => {
    expect(roundLabel(STANDARD_PLAN, 2)).toBe('Round 2 of 3');
  });
});

describe('lesson round plan', () => {
  const short = lessonPlan([120, 90, 60]);

  test('the limits follow the seconds the lesson asks for', () => {
    expect(rounds(short).map((round) => roundLimitMs(short, round))).toEqual([
      120_000, 90_000, 60_000,
    ]);
  });

  test('Eva says each length in minutes and seconds', () => {
    expect(announcement(short, 1, 'Tell it.')).toBe('Tell it. Tell it in 2 minutes.');
    expect(announcement(short, 2, 'ignored')).toBe('Again, in 1 minute 30.');
    expect(announcement(short, 3, 'ignored')).toBe('Last time, in 1 minute.');
  });

  test('one round has a single announcement and a plain label', () => {
    const single = lessonPlan([120]);
    expect(rounds(single)).toEqual([1]);
    expect(announcement(single, 1, 'Tell it.')).toBe('Tell it. Tell it in 2 minutes.');
    expect(roundLabel(single, 1)).toBe('Tell it again');
  });

  test('a round past the plan has no time', () => {
    expect(roundLimitMs(short, 4)).toBe(0);
  });
});

describe('countdown', () => {
  test('the countdown shows minutes and seconds and rounds a part second up', () => {
    expect(countdownLabel(240_000)).toBe('4:00');
    expect(countdownLabel(179_100)).toBe('3:00');
    expect(countdownLabel(59_000)).toBe('0:59');
    expect(countdownLabel(-5)).toBe('0:00');
  });
});
