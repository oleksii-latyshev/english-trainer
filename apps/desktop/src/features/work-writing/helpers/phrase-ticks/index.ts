import type { DayPhrase } from '../../types';

function escapeForPattern(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function containsWords(draft: string, wording: string): boolean {
  const trimmed = wording.trim();
  if (trimmed === '') return false;
  const body = escapeForPattern(trimmed).replace(/\s+/g, '\\s+');
  return new RegExp(`(?<![\\p{L}\\p{N}])${body}(?![\\p{L}\\p{N}])`, 'iu').test(draft);
}

export function isPhraseWritten(draft: string, phrase: DayPhrase): boolean {
  return [phrase.phrase, ...phrase.forms].some((wording) => containsWords(draft, wording));
}
