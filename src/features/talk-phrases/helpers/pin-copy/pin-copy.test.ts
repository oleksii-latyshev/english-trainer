import { describe, expect, test } from 'bun:test';
import { pinsLabel, pinTone, usedCount } from './index';

const phrases = [
  { phrase: 'it turned out that', used: false },
  { phrase: 'keep track of', used: true },
  { phrase: 'push back on', used: false },
];

describe('pin copy', () => {
  test('counts the phrases already said', () => {
    expect(usedCount(phrases)).toBe(1);
    expect(pinsLabel(phrases)).toBe('Phrases of the day, 1 of 3 used');
  });

  test('a said phrase stays used, the hinted one stands out, the rest wait', () => {
    expect(pinTone(phrases[1], 'keep track of')).toBe('used');
    expect(pinTone(phrases[0], 'it turned out that')).toBe('hinted');
    expect(pinTone(phrases[2], 'it turned out that')).toBe('waiting');
    expect(pinTone(phrases[2], null)).toBe('waiting');
  });
});
