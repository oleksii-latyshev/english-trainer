import { describe, expect, test } from 'bun:test';
import type { ShadowRun } from '../../types';
import { isFinished, shadowSummary, summaryLine } from './index';

function aTake(heard: number, total: number) {
  return { heard: 'said', take: { words: [], heard, total } };
}

const RUN: ShadowRun = {
  text: 'I shortlisted a few tools and chose it last spring.',
  chunks: ['I shortlisted a few tools', 'and chose it last spring.'],
  index: 2,
  takes: [aTake(5, 5), aTake(4, 5)],
  checkFailed: false,
};

describe('shadow summary', () => {
  test('adds up the words heard across the shadowed chunks', () => {
    expect(shadowSummary(RUN)).toEqual({ shadowed: 2, heard: 9, total: 10 });
    expect(summaryLine(shadowSummary(RUN), 2)).toBe(
      'You shadowed all 2 chunks · 9 of 10 words heard.',
    );
  });

  test('says how many chunks were said when some were skipped', () => {
    const skipped = { ...RUN, takes: [aTake(5, 5), null] };
    expect(summaryLine(shadowSummary(skipped), 2)).toBe(
      'You shadowed 1 of 2 chunks · 5 of 5 words heard.',
    );
  });

  test('a run with no takes says the chunks were only heard', () => {
    const listened = { ...RUN, takes: [null, null] };
    expect(summaryLine(shadowSummary(listened), 2)).toBe(
      'You listened to every chunk without saying them.',
    );
  });

  test('the run is finished after the last chunk', () => {
    expect(isFinished(RUN)).toBe(true);
    expect(isFinished({ ...RUN, index: 1 })).toBe(false);
  });
});
