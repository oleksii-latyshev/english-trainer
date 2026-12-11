import type { FixYesterdayCard, FixYesterdayView } from '@/core/mistakes';

export type FixPhase = 'fix' | 'say' | 'said';

export const FIX_INSTRUCTION = 'Change the marked part. Type it or say it. One try.';

export const SAY_INSTRUCTION = 'Now say the version to keep aloud.';

export const NOTHING_TO_FIX = 'Nothing to fix from earlier days. Your mistakes are on schedule.';

function isCardDone(card: FixYesterdayCard): boolean {
  return card.result !== null && card.said !== null;
}

export function currentCard(
  view: FixYesterdayView,
  pinned: number | null,
): FixYesterdayCard | null {
  const shown = pinned === null ? undefined : view.cards.find((card) => card.position === pinned);
  return shown ?? view.cards.find((card) => !isCardDone(card)) ?? null;
}

export function phaseOf(card: FixYesterdayCard): FixPhase {
  if (card.result === null) return 'fix';
  return card.said === null ? 'say' : 'said';
}

export function progressLine(view: FixYesterdayView, card: FixYesterdayCard): string {
  const index = view.cards.indexOf(card) + 1;
  return `Fix yesterday · ${index} of ${view.cards.length}`;
}

export function saidLine(card: FixYesterdayCard): string | null {
  const heard = card.said?.heard;
  if (!heard) return null;
  return card.said?.passed ? `You said it: “${heard}”` : `You said: “${heard}”`;
}

export function stepGainLine(step: number): string {
  return `Moves to step ${step} of 4 in Mistakes`;
}

export function fixKey(position: number, part: 'fix' | 'say'): string {
  return `fix-yesterday:${position}:${part}`;
}
