import { expect, it } from 'bun:test';
import { Effect, Layer } from 'effect';
import { AtomRegistry } from 'effect/reactivity';
import { Ipc, type IpcDecodeError, type IpcError, IpcEvents } from '@/core/ipc';
import { WordCaptureService } from '@/core/word-capture';
import { lookUpAtom, lookupAtom, saveStateAtom, saveWordAtom } from '../model/atoms';
import { runtime } from '../model/runtime';
import { LookupService } from '../services/lookup-service';

const SLOW = 'ballpark figure';

function makeRegistry() {
  const calls: Array<{ command: string; args: unknown }> = [];
  const ipc = Layer.succeed(Ipc, {
    invoke: (command, args) =>
      Effect.suspend((): Effect.Effect<unknown, IpcError | IpcDecodeError> => {
        calls.push({ command, args });
        const text = String(Reflect.get(Reflect.get(args ?? {}, 'request') ?? {}, 'text'));
        const delay = text === SLOW ? Effect.sleep('80 millis') : Effect.void;
        if (command === 'translate_text') {
          return delay.pipe(Effect.as({ text, native_language: 'uk', translation: `uk: ${text}` }));
        }
        if (command === 'explain_text') {
          return delay.pipe(
            Effect.as({ text, english_explanation: `Means ${text}.`, example: `Use ${text}.` }),
          );
        }
        return Effect.succeed({
          card: {
            id: 1,
            phrase: 'circle back',
            kind: 'phrasal_verb',
            normalized_phrase: 'circle back',
            meaning_or_note: 'Means circle back.',
            session_id: null,
            sequence: null,
            created_at: 0,
            last_reviewed_at: null,
            next_review_at: 86_400_000,
            interval_days: 1,
            ease_factor: 2.5,
            status: 'learning',
            is_due: false,
            times_used_on_own: 0,
            origins: [],
            translation: null,
          },
          already_saved: false,
        });
      }),
  });
  const layer = Layer.mergeAll(WordCaptureService.layer, LookupService.layer).pipe(
    Layer.provide(ipc),
    Layer.provide(IpcEvents.layer),
  );
  const registry = AtomRegistry.make({ initialValues: [[runtime.layer, layer]] });
  registry.mount(lookUpAtom);
  registry.mount(saveWordAtom);
  return { registry, calls };
}

async function until(check: () => boolean) {
  for (let attempt = 0; attempt < 200; attempt += 1) {
    if (check()) return;
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
  throw new Error('never happened');
}

it('a newer word replaces a slow lookup that never writes back', async () => {
  const { registry } = makeRegistry();
  registry.set(lookUpAtom, SLOW);
  registry.set(lookUpAtom, 'circle back');

  await until(() => {
    const lookup = registry.get(lookupAtom);
    return lookup.tag === 'looked-up' && lookup.explanation.tag === 'ready';
  });
  await new Promise((resolve) => setTimeout(resolve, 120));

  const lookup = registry.get(lookupAtom);
  expect(lookup).toEqual({
    tag: 'looked-up',
    text: 'circle back',
    translation: { tag: 'ready', value: { language: 'Ukrainian', text: 'uk: circle back' } },
    explanation: {
      tag: 'ready',
      value: { meaning: 'Means circle back.', example: 'Use circle back.' },
    },
  });
});

it('Save sends the word with its meaning', async () => {
  const { registry, calls } = makeRegistry();
  registry.set(lookUpAtom, 'circle back');
  await until(() => {
    const lookup = registry.get(lookupAtom);
    return lookup.tag === 'looked-up' && lookup.explanation.tag === 'ready';
  });

  registry.set(saveWordAtom, undefined);

  await until(() => registry.get(saveStateAtom).tag === 'saved');
  expect(registry.get(saveStateAtom)).toEqual({ tag: 'saved', alreadySaved: false });
  expect(calls[calls.length - 1]).toEqual({
    command: 'save_captured_word',
    args: { phrase: 'circle back', meaning: 'Means circle back.' },
  });
});

it('an empty word clears the panel without asking Rust', async () => {
  const { registry, calls } = makeRegistry();
  registry.set(lookUpAtom, '  ');
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(registry.get(lookupAtom)).toEqual({ tag: 'empty' });
  expect(calls).toEqual([]);
});
