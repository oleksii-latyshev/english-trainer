import { Deferred, Effect, Layer } from 'effect';
import { AtomRegistry, Reactivity } from 'effect/reactivity';
import { Ipc, IpcDecodeError, IpcError } from '@/core/ipc';
import { lookupCommandAtom } from '../model/atoms';
import { changeDraft, openPanel, submitDraft } from '../model/commands';
import { runtime } from '../model/runtime';
import { TextTranslationService } from '../services/text-translation-service';

type Gate = Deferred.Deferred<void>;

type FakeRust = {
  readonly calls: Array<{ readonly command: string; readonly args: unknown }>;
  readonly translationGates: Map<string, Gate>;
  readonly explanationGates: Map<string, Gate>;
  readonly failingTranslations: Map<string, IpcError>;
  failingExplanations: number;
};

function requestedText(args: unknown): string {
  const request: unknown = Reflect.get(args ?? {}, 'request');
  return String(Reflect.get(request ?? {}, 'text'));
}

function translationAnswer(rust: FakeRust, text: string) {
  return Effect.gen(function* () {
    const gate = rust.translationGates.get(text);
    if (gate) yield* Deferred.await(gate);
    const failure = rust.failingTranslations.get(text);
    if (failure) return yield* failure;
    return { text, native_language: 'ru', translation: `Перевод: ${text}` };
  });
}

function explanationAnswer(rust: FakeRust, text: string) {
  return Effect.gen(function* () {
    const gate = rust.explanationGates.get(text);
    if (gate) yield* Deferred.await(gate);
    if (rust.failingExplanations > 0) {
      rust.failingExplanations -= 1;
      return yield* new IpcError({ code: 'unavailable', message: 'Apple is unavailable.' });
    }
    return { text, english_explanation: `Meaning of ${text}.` };
  });
}

function answer(rust: FakeRust, command: string, args: unknown) {
  switch (command) {
    case 'translate_text':
      return translationAnswer(rust, requestedText(args));
    case 'explain_text':
      return explanationAnswer(rust, requestedText(args));
    default:
      return Effect.fail(new IpcDecodeError({ command, cause: 'unexpected command' }));
  }
}

function makeFakeRust() {
  const rust: FakeRust = {
    calls: [],
    translationGates: new Map(),
    explanationGates: new Map(),
    failingTranslations: new Map(),
    failingExplanations: 0,
  };
  const layer = Layer.succeed(Ipc, {
    invoke: (command, args) => {
      rust.calls.push({ command, args });
      return answer(rust, command, args);
    },
  });
  const serviceLayer = TextTranslationService.layer.pipe(
    Layer.provide(layer),
    Layer.provideMerge(Reactivity.layer),
  );
  return { rust, layer: serviceLayer };
}

export function makeSession() {
  const fake = makeFakeRust();
  const registry = AtomRegistry.make({ initialValues: [[runtime.layer, fake.layer]] });
  registry.mount(lookupCommandAtom);
  return { registry, rust: fake.rust };
}

export function openGate(gates: Map<string, Gate>, text: string) {
  const gate = Effect.runSync(Deferred.make<void>());
  gates.set(text, gate);
  return () => Effect.runSync(Deferred.succeed(gate, undefined));
}

export async function settle() {
  for (let turn = 0; turn < 8; turn += 1) await new Promise((resolve) => setTimeout(resolve, 0));
}

export function type(registry: AtomRegistry.AtomRegistry, text: string) {
  openPanel(registry);
  changeDraft(registry, text);
  submitDraft(registry);
}

export function commands(rust: FakeRust) {
  return rust.calls.map((call) => call.command);
}
