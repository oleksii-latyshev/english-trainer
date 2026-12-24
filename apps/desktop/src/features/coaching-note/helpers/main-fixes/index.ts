import type { LockInOffer, ReviewedConversation } from '../../types';

export type MainFix = LockInOffer['mistakes'][number];

type FixReason = NonNullable<MainFix['reason']>;

export const MAIN_FIX_COUNT = 3;

const COUNT_WORDS = ['', 'One thing', 'Two things', 'Three things'] as const;

export function mainFixes(offer: LockInOffer | null): readonly MainFix[] {
  return offer ? offer.mistakes.slice(0, MAIN_FIX_COUNT) : [];
}

export function checkingCount(conversation: ReviewedConversation): number {
  return conversation.coaching.filter((state) => state.state === 'pending').length;
}

export function fixesHeading(count: number, isChecking: boolean, hasUnchecked: boolean): string {
  if (isChecking) return 'Three things to fix';
  if (count > 0) return `${COUNT_WORDS[Math.min(count, MAIN_FIX_COUNT)]} to fix`;
  return hasUnchecked ? 'Nothing checked yet' : 'Nothing to fix today';
}

export function fixesStatus(total: number, checking: number, isLockInNext: boolean): string {
  if (checking > 0) return `Still checking ${checking} of ${total} answers. The list may change.`;
  const from = `From ${total} ${total === 1 ? 'answer' : 'answers'}.`;
  return isLockInNext ? `${from} Lock it in drills these next.` : from;
}

export function reasonLabel(reason: FixReason): string {
  switch (reason) {
    case 'phrase_of_the_week':
      return 'Phrase of the week';
    case 'repeated':
      return 'Repeated today';
    case 'came_back':
      return 'Came back';
  }
}

export function isLockInNext(offer: LockInOffer | null): boolean {
  return offer !== null && offer.phase !== 'done';
}
