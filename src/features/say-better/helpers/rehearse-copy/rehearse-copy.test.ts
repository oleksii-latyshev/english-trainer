import { describe, expect, it } from 'bun:test';
import { betterOutcome, nextLabel, outcomeLabel, positionLine, verdict } from '.';

describe('rehearse copy', () => {
  it('names the position and the pass', () => {
    expect(positionLine(0, 3, 1)).toBe('Answer 1 of 3 · Read it');
    expect(positionLine(2, 3, 3)).toBe('Answer 3 of 3 · From memory');
  });

  it('is calm about a miss', () => {
    expect(verdict(true)).toBe('You said every marked word.');
    expect(verdict(false)).toBe('Almost. Some marked words are missing.');
  });

  it('moves on pass by pass, answer by answer', () => {
    expect(nextLabel(1, false)).toBe('Next pass');
    expect(nextLabel(3, false)).toBe('Next answer');
    expect(nextLabel(3, true)).toBe('Finish');
  });

  it('labels the outcome of the third pass', () => {
    expect(outcomeLabel({ passed: true, peeked: false, comesBackInDays: 3 })).toBe(
      'From memory · back in 3 days',
    );
    expect(outcomeLabel({ passed: true, peeked: false, comesBackInDays: 1 })).toBe(
      'From memory · back in 1 day',
    );
    expect(outcomeLabel({ passed: true, peeked: false, comesBackInDays: null })).toBe(
      'From memory',
    );
    expect(outcomeLabel({ passed: true, peeked: true, comesBackInDays: null })).toBe(
      'With Peek · practice only',
    );
    expect(outcomeLabel({ passed: false, peeked: false, comesBackInDays: null })).toBe(
      'Not all yet · practice only',
    );
    expect(outcomeLabel(undefined)).toBe('Not all yet · practice only');
  });

  it('keeps a clean pass over a later weaker one', () => {
    const clean = { passed: true, peeked: false, comesBackInDays: 3 };
    const peeked = { passed: true, peeked: true, comesBackInDays: null };
    expect(betterOutcome(clean, peeked)).toBe(clean);
    expect(betterOutcome(peeked, clean)).toBe(clean);
  });
});
