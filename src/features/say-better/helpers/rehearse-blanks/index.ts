import { highlightRewrite } from '@/shared/helpers/rewrite-diff';

export type RehearsePass = 1 | 2 | 3;

export type RehearseToken = {
  readonly text: string;
  readonly isSpace: boolean;
  readonly isChanged: boolean;
  readonly isBlank: boolean;
};

const LONG_WORD_LETTERS = 4;

function letterCount(word: string): number {
  return word.replace(/[^\p{L}]/gu, '').length;
}

function tokensOf(said: string, better: string): RehearseToken[] {
  return highlightRewrite(said, better).flatMap((part) =>
    part.text
      .split(/(\s+)/)
      .filter((text) => text !== '')
      .map((text) => ({
        text,
        isSpace: /^\s+$/.test(text),
        isChanged: part.isChanged && !/^\s+$/.test(text),
        isBlank: false,
      })),
  );
}

export function rehearseTokens(said: string, better: string, pass: RehearsePass): RehearseToken[] {
  const tokens = tokensOf(said, better);
  if (pass === 1) return tokens;
  if (pass === 3) return tokens.map((token) => ({ ...token, isBlank: !token.isSpace }));
  let eligibleSeen = 0;
  return tokens.map((token) => {
    if (token.isSpace) return token;
    if (token.isChanged) return { ...token, isBlank: true };
    if (letterCount(token.text) < LONG_WORD_LETTERS) return token;
    eligibleSeen += 1;
    return { ...token, isBlank: eligibleSeen % 2 === 0 };
  });
}

export function firstLetterHint(word: string): string {
  const letter = Array.from(word.replace(/^[^\p{L}\p{N}]+/u, ''))[0] ?? '';
  return `${letter}…`;
}
