import { Effect } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import { cancelListening } from '@/core/answer-capture';
import { ipcFailureMessage } from '@/core/ipc';
import { sessionDetailsAtom } from '@/core/practice-session';
import { interruptReply, listenAgain } from '@/core/practice-turn';
import { createPlayback, speechStateAtom } from '@/core/speech';
import { wordTargetOf } from '../helpers/word-request';
import { WordHelpService } from '../services/word-help-service';
import type { WordHelpFailure, WordTarget } from '../types';
import {
  wordAnswerEntryAtom,
  wordDraftAtom,
  wordHelpAtom,
  wordHelpEntryAtom,
  wordRequestAtom,
} from './atoms';
import { runtime } from './runtime';

const WORD_FAILED = 'Eva could not find that word. Try again.';

type Request = {
  readonly target: WordTarget;
  readonly word: string;
  readonly request: number;
};

function isAwaited(registry: AtomRegistry.AtomRegistry, request: number): boolean {
  const state = registry.get(wordHelpAtom);
  return state.tag === 'loading' && state.request === request;
}

function failureMessage(failure: WordHelpFailure): string {
  return failure._tag === 'WordNotFound' ? WORD_FAILED : ipcFailureMessage(failure, WORD_FAILED);
}

const askWordAtom = runtime
  .fn(
    Effect.fn('askWord')(function* (input: Request, get: Atom.FnContext) {
      const { registry } = get;
      const words = yield* WordHelpService;
      yield* words.english(input.target, input.word).pipe(
        Effect.matchEffect({
          onSuccess: (english) =>
            Effect.sync(() => {
              if (!isAwaited(registry, input.request)) return;
              registry.set(wordAnswerEntryAtom, {
                target: input.target,
                word: input.word,
                english,
              });
              registry.set(wordHelpEntryAtom, { tag: 'closed' });
              registry.set(wordDraftAtom, '');
              createPlayback(registry).play(english, undefined, () => listenAgain(registry));
            }),
          onFailure: (failure) =>
            Effect.sync(() => {
              if (!isAwaited(registry, input.request)) return;
              registry.set(wordHelpEntryAtom, {
                tag: 'failed',
                target: input.target,
                message: failureMessage(failure),
              });
            }),
        }),
      );
    }),
    { concurrent: true },
  )
  .pipe(Atom.keepAlive);

function isEvaAudible(registry: AtomRegistry.AtomRegistry): boolean {
  const { tag } = registry.get(speechStateAtom);
  return tag === 'starting' || tag === 'speaking' || tag === 'paused';
}

export function openWordHelp(registry: AtomRegistry.AtomRegistry) {
  const target = wordTargetOf(registry.get(sessionDetailsAtom));
  if (target === null) return;
  if (isEvaAudible(registry)) interruptReply(registry, { record: false, retainPreRoll: false });
  cancelListening(registry);
  registry.set(wordDraftAtom, '');
  registry.set(wordHelpEntryAtom, { tag: 'open', target });
}

export function closeWordHelp(registry: AtomRegistry.AtomRegistry) {
  registry.set(wordHelpEntryAtom, { tag: 'closed' });
}

export function askWord(registry: AtomRegistry.AtomRegistry) {
  const state = registry.get(wordHelpAtom);
  const word = registry.get(wordDraftAtom).trim();
  if (state.tag === 'closed' || state.tag === 'loading' || word === '') return;
  const request = registry.get(wordRequestAtom) + 1;
  const { target } = state;
  registry.set(wordRequestAtom, request);
  registry.set(wordHelpEntryAtom, { tag: 'loading', target, word, request });
  registry.set(askWordAtom, { target, word, request });
}
