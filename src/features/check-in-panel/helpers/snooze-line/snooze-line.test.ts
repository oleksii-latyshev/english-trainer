import { expect, it } from 'bun:test';
import { snoozeLine } from './index';

it('names the local time the snooze ends', () => {
  expect(snoozeLine(new Date(2026, 11, 6, 14, 5).getTime())).toBe('Snoozed until 14:05');
  expect(snoozeLine(new Date(2026, 11, 6, 9, 30).getTime())).toBe('Snoozed until 09:30');
});
