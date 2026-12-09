import { describe, expect, it } from 'bun:test';
import { resultLine, streakLine, timesLine } from '.';

describe('timesLine', () => {
  it('counts the uses today against the aim', () => {
    expect(timesLine({ in_session: 2, aim: 2 })).toBe('2 times today · aim 2');
    expect(timesLine({ in_session: 1, aim: 2 })).toBe('1 time today · aim 2');
  });
});

describe('streakLine', () => {
  it('counts conversations with the word', () => {
    expect(streakLine({ streak: 1, needed: 3, aim: 2 })).toBe(
      '1 of 3 conversations with it at least twice',
    );
  });
});

describe('resultLine', () => {
  it('asks for the word next time when it was not used', () => {
    expect(resultLine({ in_session: 0, is_done: false })).toBe(
      'Not yet today. Use it twice next time.',
    );
  });

  it('says nothing while the word is being used', () => {
    expect(resultLine({ in_session: 1, is_done: false })).toBeNull();
  });

  it('celebrates a finished word', () => {
    expect(resultLine({ in_session: 2, is_done: true })).toBe(
      'Done. It is part of how you speak now.',
    );
  });
});
