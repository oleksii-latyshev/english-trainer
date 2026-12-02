import { expect, it } from 'bun:test';
import { dayName } from './index';

const NOW = new Date(2026, 11, 2, 15, 0).getTime();

function at(day: number, hour: number): number {
  return new Date(2026, 11, day, hour, 0).getTime();
}

it('names today and yesterday', () => {
  expect(dayName(at(2, 9), NOW)).toBe('today');
  expect(dayName(at(1, 23), NOW)).toBe('yesterday');
});

it('names the weekday within the last week', () => {
  expect(dayName(new Date(2026, 10, 29, 10).getTime(), NOW)).toBe('Sunday');
});

it('falls back to the date after a week', () => {
  expect(dayName(new Date(2026, 10, 20, 10).getTime(), NOW)).toBe('Nov 20');
});
