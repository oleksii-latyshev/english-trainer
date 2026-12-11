import { Effect, Stream } from 'effect';
import { Atom } from 'effect/reactivity';
import { ipcFailureMessage } from '@/core/ipc';
import { TRANSLATION_LANGUAGES } from '@/core/translation-settings';
import { type WordCapture, WordCaptureService } from '@/core/word-capture';
import { LookupService } from '../services/lookup-service';
import type { Lookup, SaveState } from '../types';
import { runtime } from './runtime';

const TRANSLATE_FAILED = 'The translation is not available right now. Try again.';
const EXPLAIN_FAILED = 'The meaning is not available right now. Try again.';
const SAVE_FAILED = 'The word could not be saved. Try again.';

export const captureAtom = Atom.make<WordCapture | null>(null).pipe(Atom.keepAlive);
export const draftAtom = Atom.make('').pipe(Atom.keepAlive);
export const lookupAtom = Atom.make<Lookup>({ tag: 'empty' }).pipe(Atom.keepAlive);
export const saveStateAtom = Atom.make<SaveState>({ tag: 'idle' }).pipe(Atom.keepAlive);

function languageName(code: string): string {
  return TRANSLATION_LANGUAGES.find((language) => language.value === code)?.label ?? code;
}

function updateLookup(get: Atom.FnContext, text: string, change: (lookup: Lookup) => Lookup) {
  const current = get(lookupAtom);
  if (current.tag === 'looked-up' && current.text === text) get.set(lookupAtom, change(current));
}

export const lookUpAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('lookUpWord')(function* (text: string, get: Atom.FnContext) {
      const service = yield* LookupService;
      get.set(saveStateAtom, { tag: 'idle' });
      if (text.trim().length === 0) {
        get.set(lookupAtom, { tag: 'empty' });
        return;
      }
      const capture = get(captureAtom);
      const request = { text, context: capture?.text === text ? capture.context : '' };
      get.set(lookupAtom, {
        tag: 'looked-up',
        text,
        translation: { tag: 'pending' },
        explanation: { tag: 'pending' },
      });
      const translation = service.translate(request).pipe(
        Effect.match({
          onSuccess: (value) =>
            updateLookup(get, text, (lookup) =>
              lookup.tag === 'looked-up'
                ? {
                    ...lookup,
                    translation: {
                      tag: 'ready',
                      value: {
                        language: languageName(value.native_language),
                        text: value.translation,
                      },
                    },
                  }
                : lookup,
            ),
          onFailure: (failure) =>
            updateLookup(get, text, (lookup) =>
              lookup.tag === 'looked-up'
                ? {
                    ...lookup,
                    translation: {
                      tag: 'failed',
                      message: ipcFailureMessage(failure, TRANSLATE_FAILED),
                    },
                  }
                : lookup,
            ),
        }),
      );
      const explanation = service.explain(request).pipe(
        Effect.match({
          onSuccess: (value) =>
            updateLookup(get, text, (lookup) =>
              lookup.tag === 'looked-up'
                ? {
                    ...lookup,
                    explanation: {
                      tag: 'ready',
                      value: { meaning: value.english_explanation, example: value.example },
                    },
                  }
                : lookup,
            ),
          onFailure: (failure) =>
            updateLookup(get, text, (lookup) =>
              lookup.tag === 'looked-up'
                ? {
                    ...lookup,
                    explanation: {
                      tag: 'failed',
                      message: ipcFailureMessage(failure, EXPLAIN_FAILED),
                    },
                  }
                : lookup,
            ),
        }),
      );
      yield* Effect.all([translation, explanation], { concurrency: 'unbounded' });
    }),
  ),
);

const refreshCaptureAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('refreshWordCapture')(function* (_: undefined, get: Atom.FnContext) {
      const service = yield* WordCaptureService;
      const capture = yield* service.current.pipe(Effect.orElseSucceed(() => null));
      if (capture === null || capture.id === get(captureAtom)?.id) return;
      get.set(captureAtom, capture);
      get.set(draftAtom, capture.text);
      get.set(lookUpAtom, capture.text);
    }),
  ),
);

export const captureListenerAtom = runtime.atom((get) =>
  Effect.flatMap(WordCaptureService, (service) =>
    Stream.merge(
      Stream.merge(service.captures, Stream.make(0)),
      Stream.fromEventListener(window, 'focus'),
    ).pipe(Stream.runForEach(() => Effect.sync(() => get.set(refreshCaptureAtom, undefined)))),
  ),
);

export const saveWordAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('saveCapturedWord')(function* (_: undefined, get: Atom.FnContext) {
      const service = yield* WordCaptureService;
      const lookup = get(lookupAtom);
      if (lookup.tag !== 'looked-up') return;
      const meaning = lookup.explanation.tag === 'ready' ? lookup.explanation.value.meaning : '';
      get.set(saveStateAtom, { tag: 'saving' });
      yield* service.saveWord(lookup.text, meaning).pipe(
        Effect.match({
          onSuccess: (saved) =>
            get.set(saveStateAtom, { tag: 'saved', alreadySaved: saved.already_saved }),
          onFailure: (failure) =>
            get.set(saveStateAtom, {
              tag: 'failed',
              message: ipcFailureMessage(failure, SAVE_FAILED),
            }),
        }),
      );
    }),
  ),
);

export const panelActionAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('wordPanelAction')(function* (action: 'hide' | 'open-memory' | 'allow-access') {
      const service = yield* WordCaptureService;
      const effects = {
        hide: service.hidePanel,
        'open-memory': service.openMemory,
        'allow-access': service.requestAccess,
      };
      yield* effects[action].pipe(Effect.ignore);
    }),
  ),
);
