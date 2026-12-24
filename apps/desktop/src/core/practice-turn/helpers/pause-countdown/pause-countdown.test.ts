import { describe, expect, it } from 'bun:test';
import { PLANNING_PAUSE_SECONDS, remainingPauseSeconds } from '.';

describe('remainingPauseSeconds', () => {
  it('starts at the full pause', () => {
    expect(remainingPauseSeconds(1000, 1000)).toBe(PLANNING_PAUSE_SECONDS);
  });

  it('rounds partial seconds up', () => {
    expect(remainingPauseSeconds(0, 5500)).toBe(15);
    expect(remainingPauseSeconds(0, 6000)).toBe(14);
  });

  it('never goes below zero', () => {
    expect(remainingPauseSeconds(0, 60_000)).toBe(0);
  });
});
