import type { ShadowResult } from '../../types';

type ShadowWord = ShadowResult['words'][number];

export type KeyedWord = ShadowWord & { readonly key: string };

export function keyedWords(words: readonly ShadowWord[]): readonly KeyedWord[] {
  const seen = new Map<string, number>();
  return words.map((word) => {
    const count = (seen.get(word.text) ?? 0) + 1;
    seen.set(word.text, count);
    return { ...word, key: `${word.text}#${count}` };
  });
}
