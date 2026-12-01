import type { LockInOffer } from '../../types';

export type PathStep = {
  readonly number: number;
  readonly label: string;
  readonly state: 'done' | 'current' | 'next';
};

const ROUNDS = 4;

function mistakesLabel(count: number): string {
  return count === 1 ? '1 mistake' : `${count} mistakes`;
}

function lockInLabel(offer: LockInOffer): string {
  const count = mistakesLabel(offer.mistakes.length);
  if (offer.phase === 'done') return `Locked in ${count}`;
  if (offer.phase === 'in_progress' && offer.round !== null) {
    return `Lock in ${count} · round ${offer.round} of ${ROUNDS}`;
  }
  return `Lock in ${count} · ~${offer.minutes} min`;
}

export function pathSteps(offer: LockInOffer): readonly PathStep[] {
  const isDone = offer.phase === 'done';
  return [
    { number: 1, label: lockInLabel(offer), state: isDone ? 'done' : 'current' },
    { number: 2, label: 'Rehearse 3 answers', state: isDone ? 'current' : 'next' },
    { number: 3, label: 'Eva brings it back tomorrow', state: 'next' },
  ];
}

export function lockInButtonLabel(offer: LockInOffer): string {
  return offer.phase === 'in_progress' ? 'Continue' : 'Lock it in';
}
