import type { LockInOffer } from '../../types';

export type PathStep = {
  readonly number: number;
  readonly label: string;
  readonly state: 'done' | 'current' | 'next';
};

function mistakesLabel(count: number): string {
  return count === 1 ? '1 mistake' : `${count} mistakes`;
}

function lockInLabel(offer: LockInOffer): string {
  const count = mistakesLabel(offer.mistakes.length);
  if (offer.phase === 'done') return `Locked in ${count}`;
  if (offer.phase === 'in_progress' && offer.round !== null) {
    const number = offer.has_fix_round ? offer.round + 1 : offer.round;
    return `Lock in ${count} · round ${number} of ${offer.has_fix_round ? 5 : 4}`;
  }
  return `Lock in ${count} · ~${offer.minutes} min`;
}

function rehearseLabel(phraseCount: number): string {
  if (phraseCount === 0) return 'Rehearse phrases';
  return phraseCount === 1 ? 'Rehearse 1 phrase' : `Rehearse ${phraseCount} phrases`;
}

export function pathSteps(offer: LockInOffer, phraseCount: number): readonly PathStep[] {
  const isDone = offer.phase === 'done';
  return [
    { number: 1, label: lockInLabel(offer), state: isDone ? 'done' : 'current' },
    { number: 2, label: rehearseLabel(phraseCount), state: isDone ? 'current' : 'next' },
    { number: 3, label: 'Eva brings it back tomorrow', state: 'next' },
  ];
}

export function lockInButtonLabel(offer: LockInOffer): string {
  return offer.phase === 'in_progress' ? 'Continue' : 'Lock it in';
}
