import { describe, expect, test } from 'bun:test';
import type { RetellOutcomeView } from '../../types';
import { lastPace } from './index';

function outcome(values: readonly number[]): RetellOutcomeView {
  return {
    session_id: 3,
    result: {
      metrics: [{ kind: 'pace', label: 'Pace', unit: 'words a minute', values, reading: '' }],
    },
  };
}

describe('last pace', () => {
  test('is the pace of the final round', () => {
    expect(lastPace(outcome([92, 108, 121]))).toBe(121);
  });

  test('is the only pace of a one-round retelling', () => {
    expect(lastPace(outcome([98]))).toBe(98);
  });

  test('is zero when no pace was measured', () => {
    expect(lastPace({ session_id: 3, result: { metrics: [] } })).toBe(0);
  });
});
