import type { AnswerGap } from '../../types';

export type MarkedPart = {
  readonly text: string;
  readonly isPhrase: boolean;
  readonly offset: number;
};

function escapeForPattern(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

export function markPhrases(text: string, wordings: readonly string[]): readonly MarkedPart[] {
  const usable = wordings
    .map((wording) => wording.trim())
    .filter((wording) => wording !== '')
    .sort((left, right) => right.length - left.length);
  if (usable.length === 0) return [{ text, isPhrase: false, offset: 0 }];
  const body = usable.map((wording) => escapeForPattern(wording).replace(/\s+/g, '\\s+')).join('|');
  const pattern = new RegExp(`(?<![\\p{L}\\p{N}])(${body})(?![\\p{L}\\p{N}])`, 'giu');
  let offset = 0;
  return text
    .split(pattern)
    .map((part, index) => {
      const marked = { text: part, isPhrase: index % 2 === 1, offset };
      offset += part.length;
      return marked;
    })
    .filter((part) => part.text !== '');
}

export function gapWording(sentence: string, gap: AnswerGap): string {
  return sentence.slice(gap.before.length, sentence.length - gap.after.length);
}

export function sentenceWordings(
  sentence: string,
  gaps: readonly AnswerGap[],
  phrasesInIt: readonly string[],
): readonly string[] {
  const own = gaps.filter((gap) => sentence.startsWith(gap.before) && sentence.endsWith(gap.after));
  return [...phrasesInIt, ...own.map((gap) => gapWording(sentence, gap))];
}
