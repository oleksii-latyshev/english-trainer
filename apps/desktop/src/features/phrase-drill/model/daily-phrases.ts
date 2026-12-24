import { Effect } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import { ipcFailureMessage } from '@/core/ipc';
import {
  DailyPhrasesService,
  type DailyPhrasesView,
  type EarlierAnswer,
  type PhraseAnswer,
  type PhraseDrillFailure,
  type PhraseStage,
  phraseDrillRuntime,
} from '@/core/phrase-drill';
import { toast } from '@/shared/ui/toast';

const ANSWER_FAILED = 'Could not save your answer. Please try again.';

export type ShownStep = { readonly position: number; readonly stage: PhraseStage };

export const dailyPhrasesViewAtom = Atom.make<DailyPhrasesView | null>(null);

export const shownStepAtom = Atom.make<ShownStep | null>(null);

export const shownEarlierAtom = Atom.make<number | null>(null);

export const placedWordsAtom = Atom.family((_key: string) => Atom.make<readonly number[]>([]));

export const answerDraftAtom = Atom.family((_key: string) => Atom.make(''));

export type AnswerMode = 'speak' | 'type' | 'heard';

export const answerModeAtom = Atom.family((_key: string) => Atom.make<AnswerMode>('speak'));

export function hearUseAnswer(
  registry: AtomRegistry.AtomRegistry,
  key: string,
  transcript: string,
) {
  registry.set(answerDraftAtom(key), transcript);
  registry.set(answerModeAtom(key), 'heard');
}

export const dailyPhrasesLoadAtom = phraseDrillRuntime.atom((get) =>
  Effect.gen(function* () {
    const service = yield* DailyPhrasesService;
    const view = yield* service.start();
    get.registry.set(dailyPhrasesViewAtom, view);
    get.registry.set(shownStepAtom, null);
    get.registry.set(shownEarlierAtom, null);
    return view;
  }),
);

function withPrompts(view: DailyPhrasesView, fresh: DailyPhrasesView): DailyPhrasesView {
  return {
    ...view,
    entries: view.entries.map((entry) => ({
      ...entry,
      build_prompt:
        fresh.entries.find((item) => item.position === entry.position)?.build_prompt ??
        entry.build_prompt,
    })),
  };
}

export const buildPromptsAtom = phraseDrillRuntime.atom((get) =>
  Effect.gen(function* () {
    const service = yield* DailyPhrasesService;
    const fresh = yield* service.start();
    const view = get.registry.get(dailyPhrasesViewAtom);
    if (view !== null) get.registry.set(dailyPhrasesViewAtom, withPrompts(view, fresh));
  }),
);

export const spokenBuildAtom = Atom.family((_key: string) => Atom.make(''));

function reportFailure<A>(effect: Effect.Effect<A, PhraseDrillFailure, DailyPhrasesService>) {
  return effect.pipe(
    Effect.tapError((failure) =>
      Effect.sync(() => toast.danger(ipcFailureMessage(failure, ANSWER_FAILED))),
    ),
  );
}

const saveDailyPhraseAnswer = Effect.fn('saveDailyPhraseAnswer')(function* (
  registry: AtomRegistry.AtomRegistry,
  request: PhraseAnswer,
) {
  const service = yield* DailyPhrasesService;
  const view = yield* reportFailure(service.answer(request));
  registry.set(dailyPhrasesViewAtom, view);
  registry.set(
    shownStepAtom,
    request.stage === 'meet' ? null : { position: request.position, stage: request.stage },
  );
});

export const answerDailyPhraseAtom = Atom.keepAlive(
  phraseDrillRuntime.fn(
    Effect.fn('answerDailyPhrase')(function* (request: PhraseAnswer, get: Atom.FnContext) {
      yield* saveDailyPhraseAnswer(get.registry, request);
    }),
  ),
);

export const leaveUseStageAtom = Atom.keepAlive(
  phraseDrillRuntime.fn(
    Effect.fn('leaveUseStage')(function* (position: number, get: Atom.FnContext) {
      const service = yield* DailyPhrasesService;
      const view = yield* reportFailure(
        service.answer({ position, stage: 'use', answer: null, input: 'typed' }),
      );
      get.registry.set(dailyPhrasesViewAtom, view);
      get.registry.set(shownStepAtom, null);
    }),
  ),
);

export const answerEarlierPhraseAtom = Atom.keepAlive(
  phraseDrillRuntime.fn(
    Effect.fn('answerEarlierPhrase')(function* (request: EarlierAnswer, get: Atom.FnContext) {
      const service = yield* DailyPhrasesService;
      const view = yield* reportFailure(service.answerEarlier(request));
      get.registry.set(dailyPhrasesViewAtom, view);
      get.registry.set(shownEarlierAtom, request.position);
    }),
  ),
);

export function leaveEarlier(registry: AtomRegistry.AtomRegistry) {
  registry.set(shownEarlierAtom, null);
}

export function showNextStep(registry: AtomRegistry.AtomRegistry) {
  registry.set(shownStepAtom, null);
}
