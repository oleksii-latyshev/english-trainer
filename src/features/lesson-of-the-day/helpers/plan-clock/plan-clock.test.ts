import { describe, expect, test } from 'bun:test';
import { clockLabel, PLAN_SECONDS, secondsLeft } from './index';

describe('plan clock', () => {
  test('counts a minute down to zero and never below it', () => {
    expect(secondsLeft(0, 0)).toBe(PLAN_SECONDS);
    expect(secondsLeft(0, 18_400)).toBe(42);
    expect(secondsLeft(0, 61_000)).toBe(0);
  });

  test('says the seconds left for screen readers', () => {
    expect(clockLabel(1)).toBe('1 second left to plan');
    expect(clockLabel(42)).toBe('42 seconds left to plan');
  });
});
