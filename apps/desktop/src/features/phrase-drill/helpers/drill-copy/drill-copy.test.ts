import { expect, it } from 'bun:test';
import {
  bubbleText,
  headLine,
  missNote,
  resultLabel,
  retriesLeft,
  summaryTitle,
  verdict,
} from './index';

const MISSED = [
  { item: 0, step: 'fill', try_number: 1, passed: false },
  { item: 1, step: 'say', try_number: 1, passed: false },
] as const;

it('names the phrase and the step on the first pass', () => {
  expect(headLine({ item: 0, step: 'learn', try_number: 1 }, 3, [])).toBe(
    'Phrase 1 of 3 · Learn it',
  );
  expect(headLine({ item: 2, step: 'say', try_number: 1 }, 3, [])).toBe('Phrase 3 of 3 · Say it');
});

it('counts the second tries that are left, including the one in front of the learner', () => {
  const first = { item: 0, step: 'fill', try_number: 2 } as const;
  const second = { item: 1, step: 'say', try_number: 2 } as const;
  expect(headLine(first, 3, MISSED)).toBe('Once more at the end · 2 left');
  const afterFirst = [...MISSED, { item: 0, step: 'fill', try_number: 2, passed: true }] as const;
  expect(retriesLeft(afterFirst, first)).toBe(2);
  expect(retriesLeft(afterFirst, second)).toBe(1);
});

it('lists what was missing, in plain words', () => {
  expect(missNote([])).toBe('Not quite.');
  expect(missNote(['out'])).toBe('Not quite. “out” is missing.');
  expect(missNote(['out', 'of'])).toBe('Not quite. “out” and “of” are missing.');
  expect(missNote(['a', 'b', 'c'])).toBe('Not quite. “a”, “b” and “c” are missing.');
});

it('gives a different verdict for typing and speaking', () => {
  expect(verdict('fill', true, [])).toBe('Right.');
  expect(verdict('say', true, [])).toBe('You used it.');
  expect(verdict('say', false, ['out'])).toBe('Not quite. “out” is missing.');
});

it('lets Eva ask the question aloud on the Say step only', () => {
  expect(bubbleText('say', 'What do you like?')).toBe('What do you like?');
  expect(bubbleText('fill', 'What do you like?')).toBe('Now put it into a new sentence.');
});

it('labels the summary rows and title', () => {
  expect(resultLabel(true)).toBe('First try');
  expect(resultLabel(false)).toBe('Second try');
  expect(resultLabel(null)).toBe('Second try');
  expect(summaryTitle(3)).toBe('3 new phrases to use.');
  expect(summaryTitle(1)).toBe('1 new phrase to use.');
});
