import { expect, it } from 'bun:test';
import { shortDate } from './index';

it('writes a date as day and month', () => {
  expect(shortDate('2026-11-05')).toBe('5 Nov');
  expect(shortDate('not-a-date')).toBe('not-a-date');
});
