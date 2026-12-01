import { describe, expect, it } from 'bun:test';
import { firstLetterHint, rehearseTokens } from '.';

const SAID = 'I work in there since two years';
const BETTER = 'I have worked there for two years every single day';

function blanks(pass: 1 | 2 | 3): string[] {
  return rehearseTokens(SAID, BETTER, pass)
    .filter((token) => token.isBlank)
    .map((token) => token.text);
}

describe('rehearseTokens', () => {
  it('reads the whole text with the changed words flagged in the first pass', () => {
    const tokens = rehearseTokens(SAID, BETTER, 1);
    expect(tokens.some((token) => token.isBlank)).toBe(false);
    expect(
      tokens
        .map((token) => token.text)
        .join('')
        .trim(),
    ).toBe(BETTER);
    expect(tokens.filter((token) => token.isChanged).length).toBeGreaterThan(0);
  });

  it('blanks every changed word and every second other long word in the second pass', () => {
    const tokens = rehearseTokens(SAID, BETTER, 2);
    for (const token of tokens.filter((candidate) => candidate.isChanged)) {
      expect(token.isBlank).toBe(true);
    }
    const others = tokens.filter((token) => !token.isSpace && !token.isChanged);
    const longOthers = others.filter((token) => token.text.replace(/\W/g, '').length >= 4);
    const blankedLong = longOthers.filter((token) => token.isBlank);
    expect(blankedLong.length).toBe(Math.floor(longOthers.length / 2));
    expect(others.filter((token) => token.text.length < 4).every((token) => !token.isBlank)).toBe(
      true,
    );
  });

  it('keeps the first of the other long words and blanks the second', () => {
    const tokens = rehearseTokens('Hello world', 'Hello brave world today again', 2);
    const byText = Object.fromEntries(tokens.map((token) => [token.text, token.isBlank]));
    expect(byText.Hello).toBe(false);
    expect(byText.world).toBe(true);
  });

  it('blanks every word and no spaces in the third pass', () => {
    const tokens = rehearseTokens(SAID, BETTER, 3);
    expect(tokens.filter((token) => token.isSpace).every((token) => !token.isBlank)).toBe(true);
    expect(tokens.filter((token) => !token.isSpace).every((token) => token.isBlank)).toBe(true);
    expect(blanks(3).length).toBe(BETTER.split(/\s+/).length);
  });

  it('is empty for an empty text', () => {
    expect(rehearseTokens(SAID, '', 2)).toEqual([]);
  });
});

describe('firstLetterHint', () => {
  it('shows the first letter and an ellipsis', () => {
    expect(firstLetterHint('worked')).toBe('w…');
    expect(firstLetterHint('"Hello,')).toBe('H…');
  });
});
