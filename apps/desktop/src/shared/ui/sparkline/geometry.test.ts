import { expect, it } from 'bun:test';
import { layoutSparkline, SPARKLINE_HEIGHT } from './geometry';

it('breaks the line at a gap and never draws a point for it', () => {
  const layout = layoutSparkline([1, 2, null, 3]);

  expect(layout.runs.map((run) => run.length)).toEqual([2, 1]);
  expect(layout.slots.map((slot) => slot.point === null)).toEqual([false, false, true, false]);
});

it('puts the largest value at the top and zero at the bottom', () => {
  const layout = layoutSparkline([0, 4]);

  expect(layout.slots[0]?.point?.y).toBeGreaterThan(layout.slots[1]?.point?.y ?? 0);
  expect(layout.slots[0]?.point?.y).toBeLessThan(SPARKLINE_HEIGHT);
});

it('draws a flat line at the bottom when every value is zero', () => {
  const layout = layoutSparkline([0, 0, 0]);

  const ys = layout.slots.map((slot) => slot.point?.y);
  expect(new Set(ys).size).toBe(1);
});

it('centres a single week', () => {
  const layout = layoutSparkline([2]);

  expect(layout.slots[0]?.x).toBe(80);
});

it('has no runs when there are no values', () => {
  expect(layoutSparkline([null, null]).runs).toEqual([]);
});
