export type RewritePart = { text: string; isChanged: boolean };

function normalizeWord(word: string): string {
  return word
    .toLowerCase()
    .replace(/[’‘]/g, "'")
    .replace(/[^\p{L}\p{N}']/gu, '');
}

function commonLengths(original: string[], rewrite: string[]): number[][] {
  const rows = original.length + 1;
  const cols = rewrite.length + 1;
  const lengths: number[][] = Array.from({ length: rows }, () => new Array<number>(cols).fill(0));
  for (let i = rows - 2; i >= 0; i--) {
    for (let j = cols - 2; j >= 0; j--) {
      lengths[i][j] =
        original[i] === rewrite[j]
          ? lengths[i + 1][j + 1] + 1
          : Math.max(lengths[i + 1][j], lengths[i][j + 1]);
    }
  }
  return lengths;
}

type Matches = { original: boolean[]; rewrite: boolean[] };

function matchedWords(original: string[], rewrite: string[]): Matches {
  const lengths = commonLengths(original, rewrite);
  const matches: Matches = {
    original: new Array<boolean>(original.length).fill(false),
    rewrite: new Array<boolean>(rewrite.length).fill(false),
  };
  let i = 0;
  let j = 0;
  while (i < original.length && j < rewrite.length) {
    if (original[i] === rewrite[j]) {
      matches.original[i] = true;
      matches.rewrite[j] = true;
      i++;
      j++;
    } else if (lengths[i + 1][j] >= lengths[i][j + 1]) {
      i++;
    } else {
      j++;
    }
  }
  return matches;
}

function mergeParts(parts: RewritePart[]): RewritePart[] {
  const merged: RewritePart[] = [];
  for (const part of parts) {
    const last = merged[merged.length - 1];
    if (last && last.isChanged === part.isChanged) last.text += part.text;
    else merged.push({ ...part });
  }
  return merged;
}

export function highlightRewrite(original: string, rewrite: string): RewritePart[] {
  const originalWords = original.split(/\s+/).map(normalizeWord).filter(Boolean);
  if (originalWords.length === 0) return rewrite ? [{ text: rewrite, isChanged: false }] : [];

  const tokens = rewrite.split(/(\s+)/).filter((token) => token !== '');
  const wordIndexes = tokens.flatMap((token, index) => (/^\s+$/.test(token) ? [] : [index]));
  const words = wordIndexes.map((index) => normalizeWord(tokens[index]));
  const flags = matchedWords(originalWords, words).rewrite.map((isMatched) => !isMatched);

  const isChangedAt = new Map(
    wordIndexes.map((tokenIndex, wordIndex) => [tokenIndex, flags[wordIndex]]),
  );
  const parts = tokens.map((text, index) => {
    const isSpace = /^\s+$/.test(text);
    if (!isSpace) return { text, isChanged: isChangedAt.get(index) === true };
    return {
      text,
      isChanged: isChangedAt.get(index - 1) === true && isChangedAt.get(index + 1) === true,
    };
  });
  return mergeParts(parts);
}

export type StruckWord = { text: string; mark: 'kept' | 'wrong' };

export function strikeOriginal(original: string, rewrite: string): StruckWord[] {
  const tokens = original.split(/\s+/).filter(Boolean);
  const rewriteWords = rewrite.split(/\s+/).map(normalizeWord).filter(Boolean);
  const wordIndexes = tokens.flatMap((token, index) => (normalizeWord(token) ? [index] : []));
  if (rewriteWords.length === 0) return tokens.map((text) => ({ text, mark: 'kept' }));
  const matched = matchedWords(
    wordIndexes.map((index) => normalizeWord(tokens[index])),
    rewriteWords,
  ).original;
  const struck = new Set(wordIndexes.filter((_, wordIndex) => !matched[wordIndex]));
  return tokens.map((text, index) => ({ text, mark: struck.has(index) ? 'wrong' : 'kept' }));
}
