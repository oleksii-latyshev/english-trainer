import { describe, expect, test } from 'bun:test';
import type { ModelAnswer } from '../../types';
import { listenNote, notReadyLine, wrongGapLine } from './index';

function answer(overrides: Partial<ModelAnswer> = {}): ModelAnswer {
  return {
    status: 'ready',
    question: 'How do you decide what to test first?',
    sentences: ['One.', 'Two.'],
    phrases_in_it: [],
    failure: null,
    shadowed: 0,
    gaps: [],
    caught: 0,
    ...overrides,
  };
}

const GAP = { sentence: 0, before: '', after: '', phrase: 'x' };

describe('not ready line', () => {
  test('says Eva is still writing while it is preparing', () => {
    expect(notReadyLine(answer({ status: 'preparing' }))).toContain('still writing');
  });

  test('names the reason when Claude Code failed', () => {
    expect(notReadyLine(answer({ status: 'failed', failure: 'signed_out' }))).toContain(
      'not signed in',
    );
    expect(notReadyLine(answer({ status: 'failed', failure: 'unavailable' }))).toContain(
      'was not found',
    );
    expect(notReadyLine(answer({ status: 'failed', failure: 'timeout' }))).toContain('too long');
    expect(notReadyLine(answer({ status: 'failed', failure: 'quota' }))).toContain('usage limit');
    expect(notReadyLine(answer({ status: 'failed', failure: null }))).toContain('could not write');
  });
});

describe('listen note', () => {
  test('counts the caught phrases and the shadowed sentences', () => {
    expect(listenNote(answer({ gaps: [GAP, GAP, GAP, GAP], caught: 3, shadowed: 6 }), true)).toBe(
      '3 of 4 phrases caught · 6 sentences shadowed',
    );
  });

  test('leaves out phrases when the answer had no gaps', () => {
    expect(listenNote(answer({ shadowed: 1 }), true)).toBe('1 sentence shadowed');
  });

  test('says why the step was skipped', () => {
    expect(listenNote(answer({ status: 'preparing' }), false)).toBe('Not ready today');
    expect(listenNote(answer(), false)).toBe('Skipped');
  });
});

describe('wrong gap line', () => {
  test('quotes what the learner wrote and what Eva said', () => {
    expect(wrongGapLine(3, ' check with ', 'check in with')).toBe(
      'Gap 3: you wrote “check with”. Eva said “check in with”.',
    );
  });
});
