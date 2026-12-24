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
import { ipcFailureMessage } from '@/core/ipc';
import { toast } from '@/shared/ui/toast';
import { WorkWritingService } from '../services/work-writing-service';
import type { SpokenTarget, SpokenView } from '../types';
import { stageAtom } from './atoms';
import { runtime } from './runtime';

const CHECK_FAILED = 'Could not check what you said. Please try again.';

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

const checkPart = Effect.fn('checkWorkSpokenPart')(function* (
  registry: AtomRegistry.AtomRegistry,
  target: SpokenTarget,
  transcript: string,
) {
  const service = yield* WorkWritingService;
  const check = yield* service
    .checkSpokenPart(target.part, transcript)
    .pipe(
      Effect.tapError((failure) =>
        Effect.sync(() => toast.danger(ipcFailureMessage(failure, CHECK_FAILED))),
      ),
    );
  const stage = registry.get(stageAtom);
  if (stage.tag !== 'say' || stage.index !== target.index) return;
  registry.set(stageAtom, { ...stage, step: { tag: 'checked', heard: transcript, check } });
});

export const spokenEffectsAtom = runtime.atom((get) => {
  const target = get(spokenTargetAtom);
  const transcript = get(transcriptAtom);
  if (target === null || transcript === '') return Effect.void;
  return checkPart(get.registry, target, transcript).pipe(
    Effect.ignore,
    Effect.ensuring(Effect.sync(() => cancelSpoken(get.registry))),
  );
});

export const spokenGuardAtom = Atom.make((get) => {
  get.addFinalizer(() => cancelSpoken(get.registry));
  return null;
});

export const spokenViewAtom = Atom.make((get): SpokenView => {
  if (get(spokenTargetAtom) === null) return { tag: 'idle' };
  return captureView(get(captureStateAtom));
});
