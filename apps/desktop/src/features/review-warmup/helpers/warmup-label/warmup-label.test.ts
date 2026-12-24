import { expect, it } from 'bun:test';
import { warmupLabel } from './index';

it('counts the due phrases the warm-up would use', () => {
  expect(warmupLabel(2)).toBe('Warm up with 2 due phrases first');
});

it('speaks of one phrase when one or none is counted as due', () => {
  expect(warmupLabel(1)).toBe('Warm up with 1 due phrase first');
  expect(warmupLabel(0)).toBe('Warm up with 1 due phrase first');
});
