import { expect, it } from 'bun:test';
import { nextReviewLine } from './index';

it('says when the item comes back, as Memory does', () => {
  expect(nextReviewLine(0)).toBe('Next review today, same as in Memory.');
  expect(nextReviewLine(1)).toBe('Next review in 1 day, same as in Memory.');
  expect(nextReviewLine(6)).toBe('Next review in 6 days, same as in Memory.');
});
