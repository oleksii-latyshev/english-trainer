import { describe, expect, test } from 'bun:test';
import { isPhraseWritten } from './index';

const KEEP = { phrase: 'keep an eye on', forms: ['keeping an eye on', 'kept an eye on'] };

describe('phrase ticks', () => {
  test('ticks the phrase itself, ignoring case', () => {
    expect(isPhraseWritten('I will Keep an eye on the logs.', KEEP)).toBe(true);
  });

  test('ticks any of its forms', () => {
    expect(isPhraseWritten('I am keeping an eye on the logs.', KEEP)).toBe(true);
    expect(isPhraseWritten('We kept an eye on it.', KEEP)).toBe(true);
  });

  test('matches whole words only', () => {
    expect(isPhraseWritten('I will keep an eye onto it.', KEEP)).toBe(false);
    expect(isPhraseWritten('Housekeep an eye on it.', KEEP)).toBe(false);
  });

  test('stays unticked when the draft does not use it', () => {
    expect(isPhraseWritten('I will watch the logs.', KEEP)).toBe(false);
    expect(isPhraseWritten('', KEEP)).toBe(false);
  });

  test('allows any spacing between the words', () => {
    expect(isPhraseWritten('keep  an\neye on it', KEEP)).toBe(true);
  });

  test('treats punctuation in a phrase literally', () => {
    const phrase = { phrase: 'a lot (of)', forms: [] };
    expect(isPhraseWritten('We have a lot (of) work', phrase)).toBe(true);
    expect(isPhraseWritten('We have a lot of work', phrase)).toBe(false);
  });
});
