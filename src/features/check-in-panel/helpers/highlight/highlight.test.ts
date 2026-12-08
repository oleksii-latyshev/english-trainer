import { describe, expect, it } from 'bun:test';
import { markConstruction } from './index';

describe('markConstruction', () => {
  it('marks the fixed words of the construction in the example', () => {
    expect(
      markConstruction('It turns out (that) …', 'It turns out the bug was in the cache.'),
    ).toEqual([
      { text: 'It turns out', isMarked: true },
      { text: ' the bug was in the cache.', isMarked: false },
    ]);
  });

  it('marks every fixed part of a two-part construction, ignoring case', () => {
    const fragments = markConstruction(
      "I'd rather … than …",
      "I'd rather fix it properly than patch it twice.",
    );
    expect(
      fragments.filter((fragment) => fragment.isMarked).map((fragment) => fragment.text),
    ).toEqual(["I'd rather", 'than']);
    expect(fragments.map((fragment) => fragment.text).join('')).toBe(
      "I'd rather fix it properly than patch it twice.",
    );
  });

  it('drops the comma of a lead-in such as "The thing is, …"', () => {
    const fragments = markConstruction('The thing is, …', 'The thing is, nobody owns it.');
    expect(fragments[0]).toEqual({ text: 'The thing is', isMarked: true });
  });

  it('leaves the sentence alone when nothing matches', () => {
    expect(markConstruction('No wonder …', 'Something else.')).toEqual([
      { text: 'Something else.', isMarked: false },
    ]);
  });
});
