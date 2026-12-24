import { describe, expect, test } from 'bun:test';
import { NO_PAUSES, type PauseTracker, trackPause } from './index';

function run(samples: readonly (readonly [number, number])[]): PauseTracker {
  return samples.reduce((tracker, [atMs, level]) => trackPause(tracker, atMs, level), NO_PAUSES);
}

describe('pause tracker', () => {
  test('a silence longer than a second that ends in speech is one pause', () => {
    expect(
      run([
        [0, 0.6],
        [100, 0.1],
        [1300, 0.6],
      ]).longPauses,
    ).toBe(1);
  });

  test('a short breath between words is not a pause', () => {
    expect(
      run([
        [0, 0.6],
        [100, 0.1],
        [700, 0.6],
      ]).longPauses,
    ).toBe(0);
  });

  test('exactly one second is not longer than a second', () => {
    expect(
      run([
        [0, 0.6],
        [100, 0.1],
        [1100, 0.6],
      ]).longPauses,
    ).toBe(0);
  });

  test('a silence that never ends in speech is not counted', () => {
    expect(
      run([
        [0, 0.6],
        [100, 0.1],
        [5000, 0.1],
      ]).longPauses,
    ).toBe(0);
  });

  test('every long pause counts', () => {
    const samples = [
      [0, 0.6],
      [100, 0.1],
      [2000, 0.6],
      [2100, 0.05],
      [4000, 0.6],
    ] as const;
    expect(run(samples).longPauses).toBe(2);
  });
});
