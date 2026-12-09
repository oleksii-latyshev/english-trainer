import { describe, expect, it } from 'bun:test';
import { countdownLabel, FRAME_STEPS } from '.';

describe('countdownLabel', () => {
  it('writes the seconds left', () => {
    expect(countdownLabel(14)).toBe('14s');
  });
});

describe('FRAME_STEPS', () => {
  it('lists the four parts of an answer in order', () => {
    expect(FRAME_STEPS.map((step) => step.label)).toEqual([
      'Point',
      'Reason',
      'Example',
      'Wrap-up',
    ]);
  });
});
