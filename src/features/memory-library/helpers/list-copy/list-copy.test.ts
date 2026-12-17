import { expect, it } from 'bun:test';
import { emptyCopy } from './index';

it('explains an empty list and invites the first save', () => {
  expect(emptyCopy('', 'all').title).toBe('No phrases saved yet');
  expect(emptyCopy(' ', 'all').title).toBe('No phrases saved yet');
});

it('says what is missing under a filter', () => {
  expect(emptyCopy('', 'due').title).toBe('Nothing due today');
  expect(emptyCopy('', 'phrase_of_the_day').title).toBe('No phrases of the day yet');
});

it('says nothing matches while a search is set', () => {
  expect(emptyCopy(' stale ', 'saved').title).toBe('Nothing matches “stale”');
});
