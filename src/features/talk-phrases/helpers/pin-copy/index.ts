import type { TalkPhrase } from '@/core/practice-session';

export type PinTone = 'used' | 'hinted' | 'waiting';

export function usedCount(phrases: readonly TalkPhrase[]): number {
  return phrases.filter((phrase) => phrase.used).length;
}

export function pinsLabel(phrases: readonly TalkPhrase[]): string {
  return `Phrases of the day, ${usedCount(phrases)} of ${phrases.length} used`;
}

export function pinTone(phrase: TalkPhrase, hint: string | null): PinTone {
  if (phrase.used) return 'used';
  return phrase.phrase === hint ? 'hinted' : 'waiting';
}
