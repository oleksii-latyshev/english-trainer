import { expect, it } from 'bun:test';
import { hourLabel, timeOfDay, timeOfMinute } from './index';

it('names the local time of a moment', () => {
  expect(timeOfDay(new Date(2026, 11, 6, 14, 5).getTime())).toBe('14:05');
  expect(timeOfDay(new Date(2026, 11, 6, 9, 30).getTime())).toBe('09:30');
});

it('names a minute of the day', () => {
  expect(timeOfMinute(8 * 60)).toBe('08:00');
  expect(timeOfMinute(21 * 60 + 30)).toBe('21:30');
});

it('labels the phrase of the hour with the hour', () => {
  expect(hourLabel(14)).toBe('Phrase of the hour · 14:00');
  expect(hourLabel(9)).toBe('Phrase of the hour · 09:00');
});
