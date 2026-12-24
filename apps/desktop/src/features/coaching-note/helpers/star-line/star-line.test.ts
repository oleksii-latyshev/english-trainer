import { describe, expect, it } from 'bun:test';
import type { TurnFeedback } from '../../types';
import { starLine } from '.';

const base: TurnFeedback = {
  focus_feedback: [],
  b2_rewrite: 'I fixed it.',
  upgrades: [],
  gaps: [],
  words_to_take: [],
};

describe('starLine', () => {
  it('names the missing STAR parts in plain words with the coach note', () => {
    expect(
      starLine({ ...base, star: { missing: ['situation', 'result'], note: 'Say how it ended.' } }),
    ).toEqual({ missing: 'Situation, Result', note: 'Say how it ended.' });
  });

  it('is absent for answers without a STAR check or with nothing missing', () => {
    expect(starLine(base)).toBeNull();
    expect(starLine({ ...base, star: { missing: [], note: 'All there.' } })).toBeNull();
  });
});
