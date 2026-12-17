import { describe, expect, test } from 'bun:test';
import { keyedWords } from './keyed-words';

describe('keyed shadow words', () => {
  test('keeps repeated words apart', () => {
    const keyed = keyedWords([
      { text: 'the', heard: true },
      { text: 'edge', heard: true },
      { text: 'the', heard: false },
    ]);
    expect(keyed.map((word) => word.key)).toEqual(['the#1', 'edge#1', 'the#2']);
    expect(keyed[2]?.heard).toBe(false);
  });
});
