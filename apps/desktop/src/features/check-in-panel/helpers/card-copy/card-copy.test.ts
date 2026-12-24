import { expect, it } from 'bun:test';
import { busyUntilLabel, cardKindLabel, foldedCopy } from './index';

it('names the card after what it asks', () => {
  expect(cardKindLabel('construction', 'phrase')).toBe('Say it in English');
  expect(cardKindLabel('construction', null)).toBe('Say it in English');
  expect(cardKindLabel('construction', 'rule')).toBe('Fix it again');
  expect(cardKindLabel('self_talk', null)).toBe('One minute about now');
});

it('says what Later and Busy did', () => {
  expect(foldedCopy('later', '')).toBe('Later — at your next break');
  expect(foldedCopy('busy', '15:10')).toBe('Quiet for an hour, until 15:10');
});

it('counts the quiet hour from now', () => {
  const start = new Date(2026, 11, 18, 14, 10).getTime();
  expect(busyUntilLabel(start)).toBe('15:10');
});
