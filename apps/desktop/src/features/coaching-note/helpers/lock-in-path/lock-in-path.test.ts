import { expect, it } from 'bun:test';
import type { LockInOffer } from '../../types';
import { lockInButtonLabel, pathSteps } from './index';

const OFFER: LockInOffer = {
  session_id: 4,
  phase: 'not_started',
  has_fix_round: false,
  round: null,
  minutes: 3,
  mistakes: [
    {
      mistake_id: 1,
      rule_title: 'Articles',
      said: 'a b',
      corrected: 'a c',
      explanation: '',
      reason: null,
    },
    {
      mistake_id: 2,
      rule_title: null,
      said: 'x y',
      corrected: 'x z',
      explanation: '',
      reason: null,
    },
    {
      mistake_id: 3,
      rule_title: null,
      said: 'p q',
      corrected: 'p r',
      explanation: '',
      reason: null,
    },
  ],
  sheets: [],
};

it('starts on step one with the number of mistakes and the minutes', () => {
  expect(pathSteps(OFFER, 3)).toEqual([
    { number: 1, label: 'Lock in 3 mistakes · ~3 min', state: 'current' },
    { number: 2, label: 'Rehearse 3 phrases', state: 'next' },
    { number: 3, label: 'Eva brings it back tomorrow', state: 'next' },
  ]);
  expect(lockInButtonLabel(OFFER)).toBe('Lock it in');
});

it('shows the round while it is in progress and offers Continue', () => {
  const started: LockInOffer = { ...OFFER, phase: 'in_progress', round: 2 };
  expect(pathSteps(started, 3)[0]).toEqual({
    number: 1,
    label: 'Lock in 3 mistakes · round 2 of 4',
    state: 'current',
  });
  expect(lockInButtonLabel(started)).toBe('Continue');
});

it('counts the fix round as the first of five rounds', () => {
  const started: LockInOffer = { ...OFFER, phase: 'in_progress', round: 0, has_fix_round: true };
  expect(pathSteps(started, 3)[0]?.label).toBe('Lock in 3 mistakes · round 1 of 5');
  expect(pathSteps({ ...started, round: 2 }, 3)[0]?.label).toBe(
    'Lock in 3 mistakes · round 3 of 5',
  );
});

it('moves the path to step two when it is done', () => {
  const done: LockInOffer = { ...OFFER, phase: 'done', mistakes: OFFER.mistakes.slice(0, 1) };
  const steps = pathSteps(done, 1);
  expect(steps[0]).toEqual({ number: 1, label: 'Locked in 1 mistake', state: 'done' });
  expect(steps[1]?.state).toBe('current');
});

it('names one phrase in the singular and falls back when there are none', () => {
  expect(pathSteps(OFFER, 1)[1]?.label).toBe('Rehearse 1 phrase');
  expect(pathSteps(OFFER, 0)[1]?.label).toBe('Rehearse phrases');
});
