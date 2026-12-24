import { describe, expect, it } from 'bun:test';
import { Effect, Layer } from 'effect';
import { AtomRegistry } from 'effect/reactivity';
import { captureStateAtom } from '@/core/answer-capture';
import { Ipc, IpcDecodeError, IpcError } from '@/core/ipc';
import { isFinished } from '../helpers/shadow-copy';
import { runtime } from '../model/runtime';
import {
  chunkAgain,
  chunkCaptureViewAtom,
  closeShadowing,
  nextChunk,
  releaseShadowing,
  sayChunk,
  shadowEffectsAtom,
  shadowRunAtom,
  startShadowing,
} from '../model/shadow';
import { ShadowAnswerService } from '../services/shadow-answer-service';

Reflect.set(globalThis, 'isTauri', true);

const BETTER = 'I shortlisted a few tools and chose it last spring.';

type Backend = { calls: unknown[]; fails: boolean };

function layerOf(backend: Backend) {
  const ipc = Layer.succeed(Ipc, {
    invoke: (command, args) =>
      Effect.suspend((): Effect.Effect<unknown, IpcError | IpcDecodeError> => {
        if (command !== 'check_shadow_chunk') {
          return Effect.fail(new IpcDecodeError({ command, cause: 'unexpected' }));
        }
        backend.calls.push(args);
        if (backend.fails) {
          return Effect.fail(new IpcError({ code: 'unavailable', message: 'Try later.' }));
        }
        const words = String(Reflect.get(args ?? {}, 'chunk'))
          .split(' ')
          .map((text) => ({ text, heard: true }));
        return Effect.succeed({ words, heard: words.length, total: words.length });
      }),
  });
  return ShadowAnswerService.layer.pipe(Layer.provide(ipc));
}

function opened(backend: Backend) {
  const registry = AtomRegistry.make({ initialValues: [[runtime.layer, layerOf(backend)]] });
  registry.mount(shadowEffectsAtom);
  return registry;
}

function said(registry: AtomRegistry.AtomRegistry, text: string) {
  registry.set(captureStateAtom, {
    tag: 'transcript',
    text,
    durationMs: 1200,
    speechStoppedAtMs: 1100,
  });
}

async function until(check: () => boolean) {
  for (let attempt = 0; attempt < 400; attempt += 1) {
    if (check()) return;
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
  throw new Error('the shadowing never reached the expected state');
}

describe('shadowing a better version', () => {
  it('checks each chunk against what was said and finishes after the last one', async () => {
    const backend: Backend = { calls: [], fails: false };
    const registry = opened(backend);
    expect(startShadowing(registry, BETTER)).toBe('I shortlisted a few tools');

    sayChunk(registry);
    said(registry, 'I shortlisted a few tools');
    await until(() => registry.get(shadowRunAtom)?.takes[0] !== null);
    expect(backend.calls).toEqual([
      { chunk: 'I shortlisted a few tools', transcript: 'I shortlisted a few tools' },
    ]);
    expect(registry.get(chunkCaptureViewAtom).tag).toBe('idle');

    expect(nextChunk(registry)).toBe('and chose it last spring.');
    sayChunk(registry);
    said(registry, 'and chose it last spring');
    await until(() => registry.get(shadowRunAtom)?.takes[1] !== null);

    expect(nextChunk(registry)).toBeNull();
    const run = registry.get(shadowRunAtom);
    expect(run !== null && isFinished(run)).toBe(true);
  });

  it('a failed check keeps the chunk open to say again', async () => {
    const registry = opened({ calls: [], fails: true });
    startShadowing(registry, BETTER);
    sayChunk(registry);
    said(registry, 'I shortlisted a few tools');
    await until(() => registry.get(shadowRunAtom)?.checkFailed === true);
    expect(registry.get(shadowRunAtom)?.takes[0]).toBeNull();
    expect(registry.get(chunkCaptureViewAtom).tag).toBe('idle');
  });

  it('again clears the take of the current chunk only', async () => {
    const registry = opened({ calls: [], fails: false });
    startShadowing(registry, BETTER);
    sayChunk(registry);
    said(registry, 'I shortlisted a few tools');
    await until(() => registry.get(shadowRunAtom)?.takes[0] !== null);
    chunkAgain(registry);
    expect(registry.get(shadowRunAtom)?.takes[0]).toBeNull();
    expect(registry.get(shadowRunAtom)?.index).toBe(0);
  });

  it('waits while another answer holds the microphone', () => {
    const registry = opened({ calls: [], fails: false });
    startShadowing(registry, BETTER);
    registry.set(captureStateAtom, { tag: 'requesting' });
    expect(registry.get(chunkCaptureViewAtom).tag).toBe('busy');
  });

  it('leaving another card keeps the run, leaving its own card or closing ends it', () => {
    const registry = opened({ calls: [], fails: false });
    startShadowing(registry, BETTER);
    releaseShadowing(registry, 'Another answer.');
    expect(registry.get(shadowRunAtom)?.text).toBe(BETTER);
    releaseShadowing(registry, BETTER);
    expect(registry.get(shadowRunAtom)).toBeNull();
    startShadowing(registry, BETTER);
    sayChunk(registry);
    closeShadowing(registry);
    expect(registry.get(shadowRunAtom)).toBeNull();
    expect(registry.get(captureStateAtom).tag).toBe('idle');
  });
});
