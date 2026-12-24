import { Effect, Stream } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import {
  cancelsAnswer,
  capturedTranscript,
  captureStateAtom,
  captureView,
  resetCapture,
  startListening,
  stopListening,
  transcribeAgain,
} from '@/core/answer-capture';
import { mistakesRuntime } from '@/core/mistakes';
import type { SpokenTarget, SpokenView } from '../types';
import { heardAtom } from './atoms';

const spokenTargetAtom = Atom.keepAlive(Atom.make<SpokenTarget | null>(null));

const transcriptAtom = Atom.make((get): string => capturedTranscript(get(captureStateAtom)));

export function startSpoken(registry: AtomRegistry.AtomRegistry, target: SpokenTarget) {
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

export function releaseSpoken(registry: AtomRegistry.AtomRegistry, key: string) {
  const isOwnCapture = registry.get(spokenTargetAtom)?.key === key;
  const isSaving = capturedTranscript(registry.get(captureStateAtom)) !== '';
  if (isOwnCapture && !isSaving) cancelSpoken(registry);
}

export const spokenEffectsAtom = mistakesRuntime.atom((get) => {
  const target = get(spokenTargetAtom);
  const transcript = get(transcriptAtom);
  if (target === null || transcript === '') return Effect.void;
  return Effect.gen(function* () {
    get.registry.set(heardAtom(target.key), transcript);
    yield* target.onTranscript(transcript);
  }).pipe(Effect.ignore, Effect.ensuring(Effect.sync(() => cancelSpoken(get.registry))));
});

export const spokenGuardAtom = Atom.make((get) => {
  get.addFinalizer(() => cancelSpoken(get.registry));
  return null;
});

export const spokenViewAtom = Atom.family((key: string) =>
  Atom.make((get): SpokenView => {
    const target = get(spokenTargetAtom);
    if (target === null) return { tag: 'idle' };
    if (target.key !== key) return { tag: 'busy' };
    return captureView(get(captureStateAtom));
  }),
);

function cancelOnEscape(registry: AtomRegistry.AtomRegistry, event: KeyboardEvent) {
  const target = registry.get(spokenTargetAtom);
  if (target === null) return;
  const press = {
    key: event.key,
    isRepeat: event.repeat,
    isComposing: event.isComposing,
    hasModifier: event.metaKey || event.ctrlKey || event.altKey,
  };
  if (!cancelsAnswer(press, registry.get(spokenViewAtom(target.key)).tag)) return;
  event.preventDefault();
  cancelSpoken(registry);
}

export const spokenKeyboardAtom = mistakesRuntime.atom((get) => {
  const { registry } = get;
  return Stream.fromEventListener<KeyboardEvent>(window, 'keydown').pipe(
    Stream.runForEach((event) => Effect.sync(() => cancelOnEscape(registry, event))),
  );
});
