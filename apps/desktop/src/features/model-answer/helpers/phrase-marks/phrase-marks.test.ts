import { describe, expect, test } from 'bun:test';
import { gapWording, markPhrases, sentenceWordings } from './index';

const GAP = { sentence: 1, before: 'So I ', after: ' the edge cases.', phrase: 'keep an eye on' };

describe('phrase marks', () => {
  test('splits a sentence around the phrases', () => {
    expect(markPhrases('So I keep an eye on the edge cases.', ['keep an eye on'])).toEqual([
      { text: 'So I ', isPhrase: false, offset: 0 },
      { text: 'keep an eye on', isPhrase: true, offset: 5 },
      { text: ' the edge cases.', isPhrase: false, offset: 19 },
    ]);
  });

  test('ignores case and prefers the longest wording', () => {
    expect(markPhrases('To be honest, yes.', ['be', 'to be honest'])).toEqual([
      { text: 'To be honest', isPhrase: true, offset: 0 },
      { text: ', yes.', isPhrase: false, offset: 12 },
    ]);
  });

  test('marks nothing without wordings', () => {
    expect(markPhrases('Plain text.', [])).toEqual([
      { text: 'Plain text.', isPhrase: false, offset: 0 },
    ]);
  });

  test('does not mark part of a longer word', () => {
    expect(markPhrases('The keeper arrived.', ['keep'])).toEqual([
      { text: 'The keeper arrived.', isPhrase: false, offset: 0 },
    ]);
  });

  test('reads the gap wording out of its sentence', () => {
    expect(gapWording('So I kept an eye on the edge cases.', GAP)).toBe('kept an eye on');
  });

  test('adds the wording used in the sentence to the phrases of the answer', () => {
    expect(
      sentenceWordings('So I kept an eye on the edge cases.', [GAP], ['keep an eye on']),
    ).toEqual(['keep an eye on', 'kept an eye on']);
    expect(sentenceWordings('Another sentence.', [GAP], [])).toEqual([]);
  });
});
