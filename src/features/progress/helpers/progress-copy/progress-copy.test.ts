import { expect, it } from 'bun:test';
import {
  formatRate,
  hasAnyWeek,
  latestValue,
  plural,
  rangeNote,
  shortDate,
  whichWeek,
} from './index';

const WEEKS = ['2026-09-14', '2026-09-21', '2026-09-28', '2026-10-05'];

it('writes a date as day and month', () => {
  expect(shortDate('2026-11-05')).toBe('5 Nov');
  expect(shortDate('not-a-date')).toBe('not-a-date');
});

it('finds the latest week that has a value and skips gaps', () => {
  expect(latestValue([1, 2, null, null])).toEqual({ value: 2, weekIndex: 1 });
  expect(latestValue([null, null])).toBeNull();
  expect(latestValue([0, null])).toEqual({ value: 0, weekIndex: 0 });
});

it('tells whether any week has data', () => {
  expect(hasAnyWeek([null, 0])).toBe(true);
  expect(hasAnyWeek([null, null])).toBe(false);
});

it('shows whole numbers without a decimal and others with one', () => {
  expect(formatRate(3)).toBe('3');
  expect(formatRate(2.14)).toBe('2.1');
});

it('names the current week and an earlier one', () => {
  expect(whichWeek({ value: 1, weekIndex: 3 }, WEEKS)).toBe('This week');
  expect(whichWeek({ value: 1, weekIndex: 1 }, WEEKS)).toBe('Week of 21 Sep');
});

it('chooses singular or plural', () => {
  expect(plural(1, 'week', 'weeks')).toBe('week');
  expect(plural(3, 'week', 'weeks')).toBe('weeks');
});

it('describes the span and says gaps stay empty', () => {
  expect(rangeNote(WEEKS)).toBe(
    'Weeks of 14 Sep to 5 Oct. Weeks without a conversation stay empty.',
  );
  expect(rangeNote([])).toBe('');
});
