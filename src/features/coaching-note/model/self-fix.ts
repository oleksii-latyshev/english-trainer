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
import {
  type DebriefSelfFix,
  type InputKind,
  MISTAKES,
  MistakesService,
  mistakesRuntime,
} from '@/core/mistakes';
import { toast } from '@/shared/ui/toast';
import { answerKey, targetOfKey } from '../helpers/answer-key';
import type { AnswerTarget, SelfFixSpeechView } from '../types';

const ANSWER_FAILED = 'Could not save your answer. Please try again.';

export const selfFixAtom = Atom.family((_key: string) => Atom.make<DebriefSelfFix | null>(null));

export const selfFixDraftAtom = Atom.family((_key: string) => Atom.make<string | null>(null));

export const selfFixHeardAtom = Atom.family((_key: string) => Atom.make(false));

export const selfFixLoadAtom = Atom.family((key: string) =>
  mistakesRuntime.atom((get) =>
    Effect.gen(function* () {
      const target = targetOfKey(key);
      const service = yield* MistakesService;
      const fix = yield* service.debriefSelfFix(target.sessionId, target.sequence);
      get.registry.set(selfFixAtom(key), fix);
      return fix;
    }),
  ),
);

export type SelfFixAnswer = {
  readonly target: AnswerTarget;
  readonly answer: string | null;
  readonly input: InputKind;
};

const saveSelfFix = Effect.fn('saveSelfFix')(function* (
  registry: AtomRegistry.AtomRegistry,
  request: SelfFixAnswer,
) {
  const service = yield* MistakesService;
  const fix = yield* service
    .answerDebriefSelfFix(
      request.target.sessionId,
      request.target.sequence,
      request.answer,
      request.input,
    )
    .pipe(
      Effect.tapError((failure) =>
        Effect.sync(() => toast.danger(ipcFailureMessage(failure, ANSWER_FAILED))),
      ),
    );
  registry.set(selfFixAtom(answerKey(request.target)), fix);
});

export const submitSelfFixAtom = Atom.keepAlive(
  mistakesRuntime.fn(
    Effect.fn('submitSelfFix')(function* (request: SelfFixAnswer, get: Atom.FnContext) {
      yield* saveSelfFix(get.registry, request);
    }),
    { reactivityKeys: MISTAKES },
  ),
);

const speechTargetAtom = Atom.keepAlive(Atom.make<AnswerTarget | null>(null));

const transcriptAtom = Atom.make((get): string => capturedTranscript(get(captureStateAtom)));

export function startSelfFixSpeech(registry: AtomRegistry.AtomRegistry, target: AnswerTarget) {
  registry.set(speechTargetAtom, target);
  resetCapture(registry);
  startListening(registry, { mode: 'manual', discardPreRoll: false, untilStopped: true });
}

export function stopSelfFixSpeech(registry: AtomRegistry.AtomRegistry) {
  stopListening(registry);
}

export function retrySelfFixTranscription(registry: AtomRegistry.AtomRegistry) {
  transcribeAgain(registry);
}

export function cancelSelfFixSpeech(registry: AtomRegistry.AtomRegistry) {
  if (registry.get(speechTargetAtom) === null) return;
  registry.set(speechTargetAtom, null);
  resetCapture(registry);
}

export const selfFixSpeechEffectsAtom = mistakesRuntime.atom((get) => {
  const target = get(speechTargetAtom);
  const transcript = get(transcriptAtom);
  if (target === null || transcript === '') return Effect.void;
  const key = answerKey(target);
  return Effect.sync(() => {
    get.registry.set(selfFixDraftAtom(key), transcript);
    get.registry.set(selfFixHeardAtom(key), true);
  }).pipe(Effect.ensuring(Effect.sync(() => cancelSelfFixSpeech(get.registry))));
});

export const selfFixSpeechViewAtom = Atom.family((key: string) =>
  Atom.make((get): SelfFixSpeechView => {
    const target = get(speechTargetAtom);
    if (target === null) return { tag: 'idle' };
    if (answerKey(target) !== key) return { tag: 'busy' };
    return captureView(get(captureStateAtom));
  }),
);
