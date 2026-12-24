import { expect, it } from 'bun:test';
import type { ProgressSnapshot } from '../../types';
import { progressHighlights } from './index';

function progressWith(
  rates: readonly (number | null)[],
  ownWords: readonly (number | null)[],
): ProgressSnapshot {
  return {
    mistakes: { per_100_words: rates },
    own_speech: { per_week: ownWords },
  } as ProgressSnapshot;
}

it('shows the earliest and the latest mistake rate and marks a fall', () => {
  const highlights = progressHighlights(progressWith([6.1, null, 5, null, 4.3, null], []));
  expect(highlights.mistakeRate).toEqual({ label: '6.1 → 4.3', fell: true });
});

it('does not mark a rise as a fall', () => {
  const highlights = progressHighlights(progressWith([null, 3, 4], []));
  expect(highlights.mistakeRate).toEqual({ label: '3 → 4', fell: false });
});

it('shows a single rate once and has none without conversations', () => {
  expect(progressHighlights(progressWith([null, 2.5, null], [])).mistakeRate).toEqual({
    label: '2.5',
    fell: false,
  });
  expect(progressHighlights(progressWith([null, null], [])).mistakeRate).toBeNull();
});

it('counts the own-speech words of the last four weeks', () => {
  const highlights = progressHighlights(progressWith([], [9, null, 1, 2, null, 4]));
  expect(highlights.ownWords).toBe(7);
});
