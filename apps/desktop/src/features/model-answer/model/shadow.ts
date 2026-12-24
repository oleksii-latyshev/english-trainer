import { Effect } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import {
  type CaptureView,
  capturedTranscript,
  captureStateAtom,
  captureView,
  resetCapture,
  startListening,
  stopListening,
  transcribeAgain,
} from '@/core/answer-capture';
import { createPlayback } from '@/core/speech';
import { ModelAnswerService } from '../services/model-answer-service';
import type { ShadowOutcome } from '../types';
import { modelAnswerAtom } from './atoms';
import { runtime } from './runtime';

const shadowTargetAtom = Atom.keepAlive(Atom.make<number | null>(null));

const transcriptAtom = Atom.make((get): string => capturedTranscript(get(captureStateAtom)));

export const shadowOutcomeAtom = Atom.keepAlive(Atom.make<ShadowOutcome | null>(null));

export function startShadow(registry: AtomRegistry.AtomRegistry, index: number) {
  registry.set(shadowOutcomeAtom, null);
  registry.set(shadowTargetAtom, index);
  resetCapture(registry);
  startListening(registry, { mode: 'manual', discardPreRoll: false, untilStopped: true });
}

export function stopShadow(registry: AtomRegistry.AtomRegistry) {
  stopListening(registry);
}

export function retryShadowTranscription(registry: AtomRegistry.AtomRegistry) {
  transcribeAgain(registry);
}

export function cancelShadow(registry: AtomRegistry.AtomRegistry) {
  if (registry.get(shadowTargetAtom) === null) return;
  registry.set(shadowTargetAtom, null);
  resetCapture(registry);
}

export function clearShadowOutcome(registry: AtomRegistry.AtomRegistry) {
  registry.set(shadowOutcomeAtom, null);
}

const checkTake = Effect.fn('checkShadowTake')(function* (
  registry: AtomRegistry.AtomRegistry,
  index: number,
  transcript: string,
) {
  const service = yield* ModelAnswerService;
  const take = yield* service.checkTake(index, transcript);
  registry.set(shadowOutcomeAtom, { tag: 'checked', index, heard: transcript, take });
  registry.refresh(modelAnswerAtom);
});

export const shadowEffectsAtom = runtime.atom((get) => {
  const index = get(shadowTargetAtom);
  const transcript = get(transcriptAtom);
  if (index === null || transcript === '') return Effect.void;
  return checkTake(get.registry, index, transcript).pipe(
    Effect.tapError(() =>
      Effect.sync(() => get.registry.set(shadowOutcomeAtom, { tag: 'failed', index })),
    ),
    Effect.ignore,
    Effect.ensuring(Effect.sync(() => cancelShadow(get.registry))),
  );
});

export const shadowGuardAtom = Atom.make((get) => {
  get.addFinalizer(() => {
    cancelShadow(get.registry);
    createPlayback(get.registry).stop();
  });
  return null;
});

export const shadowViewAtom = Atom.make((get): CaptureView => {
  if (get(shadowTargetAtom) === null) return { tag: 'idle' };
  return captureView(get(captureStateAtom));
});
