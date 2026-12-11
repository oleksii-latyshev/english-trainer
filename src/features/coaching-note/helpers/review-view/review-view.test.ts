import { describe, expect, it } from 'bun:test';
import type { TurnFeedback } from '../../types';
import { reviewView } from '.';

const feedback: TurnFeedback = {
  focus_feedback: [],
  b2_rewrite: 'Every bank sends them.',
  upgrades: [],
  gaps: [],
  words_to_take: [],
};

describe('reviewView', () => {
  it('turns each coaching state into what the review shows', () => {
    expect(reviewView({ state: 'pending' })).toEqual({ tag: 'pending' });
    expect(reviewView({ state: 'paused' })).toEqual({ tag: 'paused' });
    expect(reviewView({ state: 'failed', reason: 'signed_out' })).toEqual({
      tag: 'failed',
      reason: 'signed_out',
    });
    expect(reviewView({ state: 'ready', feedback })).toEqual({ tag: 'ready', feedback });
  });

  it('treats an answer without a coaching state as one that could not be checked', () => {
    expect(reviewView(undefined)).toEqual({ tag: 'failed', reason: 'other' });
  });
});
