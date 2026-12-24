import { Atom } from 'effect/reactivity';
import { sessionDetailsAtom } from '@/core/practice-session';
import { isSameQuestion, wordTargetOf } from '../helpers/word-request';
import type { WordAnswer, WordHelpState } from '../types';

const CLOSED: WordHelpState = { tag: 'closed' };

export const wordHelpEntryAtom = Atom.keepAlive(Atom.make<WordHelpState>(CLOSED));

export const wordDraftAtom = Atom.keepAlive(Atom.make(''));

export const wordAnswerEntryAtom = Atom.keepAlive(Atom.make<WordAnswer | null>(null));

export const wordRequestAtom = Atom.keepAlive(Atom.make(0));

const currentTargetAtom = Atom.make((get) => wordTargetOf(get(sessionDetailsAtom)));

export const wordHelpAtom = Atom.make((get): WordHelpState => {
  const entry = get(wordHelpEntryAtom);
  if (entry.tag === 'closed') return entry;
  return isSameQuestion(entry.target, get(currentTargetAtom)) ? entry : CLOSED;
});

export const isAskingWordAtom = Atom.make((get) => get(wordHelpAtom).tag !== 'closed');

export const wordAnswerAtom = Atom.make((get): WordAnswer | null => {
  const answer = get(wordAnswerEntryAtom);
  if (answer === null) return null;
  return isSameQuestion(answer.target, get(currentTargetAtom)) ? answer : null;
});
