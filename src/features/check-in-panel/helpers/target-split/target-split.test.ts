import { expect, it } from 'bun:test';
import { splitTarget } from './index';

it('marks the target wherever it sits, ignoring case', () => {
  expect(splitTarget('I am tired; However, I work.', 'however')).toEqual({
    before: 'I am tired; ',
    mark: 'However',
    after: ', I work.',
  });
});

it('leaves the text alone when the target is missing or empty', () => {
  expect(splitTarget('I am tired.', 'however')).toEqual({
    before: 'I am tired.',
    mark: '',
    after: '',
  });
  expect(splitTarget('I am tired.', '').mark).toBe('');
});
