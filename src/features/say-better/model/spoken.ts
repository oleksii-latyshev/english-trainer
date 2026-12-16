import { Effect } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import {
  capturedTranscript,
  captureStateAtom,
  captureView,
  resetCapture,
  startListening,
  stopListening,
  transcribeAgain,
} from '@/core/answer-capture';
import { type AnswerTarget, sayBetterRuntime } from '@/core/say-better';
import { cardKey } from '../helpers/run-copy';
import type { SpokenView } from '../types';
import { answerCard } from './atoms';

const spokenTargetAtom = Atom.keepAlive(Atom.make<AnswerTarget | null>(null));

const transcriptAtom = Atom.make((get): string => capturedTranscript(get(captureStateAtom)));

export function startSpoken(registry: AtomRegistry.AtomRegistry, target: AnswerTarget) {
  registry.set(spokenTargetAtom, target);
  resetCapture(registry);
  startListening(registry, { mode: 'manual', discardPreRoll: false, untilStopped: true });
}

export function stopSpoken(registry: AtomRegistry.AtomRegistry) {
  stopListening(registry);
}

export function retrySpokenTranscription(registry: AtomRegistry.AtomRegistry) {
  transcribeAgain(registry);
}

export function cancelSpoken(registry: AtomRegistry.AtomRegistry) {
  if (registry.get(spokenTargetAtom) === null) return;
  registry.set(spokenTargetAtom, null);
  resetCapture(registry);
}

export const spokenEffectsAtom = sayBetterRuntime.atom((get) => {
  const target = get(spokenTargetAtom);
  const transcript = get(transcriptAtom);
  if (target === null || transcript === '') return Effect.void;
  return answerCard(get.registry, target, transcript).pipe(
    Effect.ignore,
    Effect.ensuring(Effect.sync(() => cancelSpoken(get.registry))),
  );
});

export const spokenGuardAtom = Atom.make((get) => {
  get.addFinalizer(() => cancelSpoken(get.registry));
  return null;
});

export const spokenViewAtom = Atom.family((key: string) =>
  Atom.make((get): SpokenView => {
    const target = get(spokenTargetAtom);
    if (target === null) return { tag: 'idle' };
    if (cardKey(target) !== key) return { tag: 'busy' };
    return captureView(get(captureStateAtom));
  }),
);
