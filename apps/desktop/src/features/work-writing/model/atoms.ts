import { Atom } from 'effect/reactivity';
import type { RunStage } from '../types';

export const PICK: RunStage = { tag: 'pick' };

export const stageAtom = Atom.make<RunStage>(PICK);

export const draftAtom = Atom.keepAlive(Atom.make(''));

export const checkFailureAtom = Atom.keepAlive(Atom.make<string | null>(null));
