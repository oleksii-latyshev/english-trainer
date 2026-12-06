export type Fragment = { readonly text: string; readonly isMarked: boolean };

const LEADING_OR_TRAILING_PUNCTUATION = /^[\s,.;:!?]+|[\s,.;:!?]+$/g;

function escapePattern(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function constructionWords(construction: string): string[] {
  return construction
    .replace(/\([^)]*\)/g, ' ')
    .split('…')
    .map((part) => part.replace(LEADING_OR_TRAILING_PUNCTUATION, '').replace(/\s+/g, ' '))
    .filter((part) => part !== '')
    .sort((first, second) => second.length - first.length);
}

export function markConstruction(construction: string, sentence: string): readonly Fragment[] {
  const words = constructionWords(construction);
  if (words.length === 0) return [{ text: sentence, isMarked: false }];
  const pattern = new RegExp(`(${words.map(escapePattern).join('|')})`, 'gi');
  return sentence
    .split(pattern)
    .map((text, index) => ({ text, isMarked: index % 2 === 1 }))
    .filter((fragment) => fragment.text !== '');
}
