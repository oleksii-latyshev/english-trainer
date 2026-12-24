import { describe, expect, test } from 'bun:test';
import type { LockInOffer } from '../../types';
import { fixesHeading, fixesStatus, isLockInNext, mainFixes, reasonLabel } from '.';

function preview(id: number): LockInOffer['mistakes'][number] {
  return {
    mistake_id: id,
    rule_title: null,
    said: 'a b',
    corrected: 'a c',
    explanation: '',
    reason: null,
  };
}

const offer: LockInOffer = {
  session_id: 1,
  phase: 'not_started',
  has_fix_round: true,
  round: null,
  minutes: 5,
  mistakes: [1, 2, 3, 4, 5].map(preview),
  sheets: [],
};

describe('main fixes', () => {
  test('keep the first three of the Lock it in order', () => {
    expect(mainFixes(offer).map((fix) => fix.mistake_id)).toEqual([1, 2, 3]);
    expect(mainFixes(null)).toEqual([]);
  });

  test('the heading counts the fixes and names an empty or unchecked Debrief', () => {
    expect(fixesHeading(3, false, false)).toBe('Three things to fix');
    expect(fixesHeading(1, false, false)).toBe('One thing to fix');
    expect(fixesHeading(0, true, false)).toBe('Three things to fix');
    expect(fixesHeading(0, false, false)).toBe('Nothing to fix today');
    expect(fixesHeading(0, false, true)).toBe('Nothing checked yet');
  });

  test('the status line says what is still being checked', () => {
    expect(fixesStatus(10, 6, true)).toBe('Still checking 6 of 10 answers. The list may change.');
    expect(fixesStatus(10, 0, true)).toBe('From 10 answers. Lock it in drills these next.');
    expect(fixesStatus(1, 0, false)).toBe('From 1 answer.');
  });

  test('a reason reads as a short chip', () => {
    expect(reasonLabel('repeated')).toBe('Repeated today');
    expect(reasonLabel('came_back')).toBe('Came back');
    expect(reasonLabel('phrase_of_the_week')).toBe('Phrase of the week');
  });

  test('Lock it in is next until it is done', () => {
    expect(isLockInNext(offer)).toBe(true);
    expect(isLockInNext({ ...offer, phase: 'done' })).toBe(false);
    expect(isLockInNext(null)).toBe(false);
  });
});
