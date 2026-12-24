export type HeardWord = { readonly text: string; readonly heard: boolean };

export type KeyedWord = HeardWord & { readonly key: string };

export function keyedWords(words: readonly HeardWord[]): readonly KeyedWord[] {
  const seen = new Map<string, number>();
  return words.map((word) => {
    const count = (seen.get(word.text) ?? 0) + 1;
    seen.set(word.text, count);
    return { ...word, key: `${word.text}#${count}` };
  });
}
