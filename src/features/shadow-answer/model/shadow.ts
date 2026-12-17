import { Effect } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import {
  capturedTranscript,
  captureStateAtom,
  captureView,
  isCapturing,
  resetCapture,
  startListening,
  stopListening,
  transcribeAgain,
} from '@/core/answer-capture';
import { shadowChunks } from '../helpers/chunks';
import { ShadowAnswerService } from '../services/shadow-answer-service';
import type { ChunkCaptureView, ChunkTake, ShadowRun } from '../types';
import { runtime } from './runtime';

export const shadowRunAtom = Atom.keepAlive(Atom.make<ShadowRun | null>(null));

const capturedChunkAtom = Atom.keepAlive(Atom.make<number | null>(null));

const transcriptAtom = Atom.make((get): string => capturedTranscript(get(captureStateAtom)));

function updateRun(registry: AtomRegistry.AtomRegistry, change: (run: ShadowRun) => ShadowRun) {
  const run = registry.get(shadowRunAtom);
  if (run !== null) registry.set(shadowRunAtom, change(run));
}

function withTake(run: ShadowRun, index: number, take: ChunkTake | null): ShadowRun {
  return { ...run, takes: run.takes.map((known, at) => (at === index ? take : known)) };
}

export function currentChunk(run: ShadowRun): string | null {
  return run.chunks[run.index] ?? null;
}

export function cancelChunk(registry: AtomRegistry.AtomRegistry) {
  if (registry.get(capturedChunkAtom) === null) return;
  registry.set(capturedChunkAtom, null);
  resetCapture(registry);
}

export function startShadowing(registry: AtomRegistry.AtomRegistry, text: string): string | null {
  const chunks = shadowChunks(text);
  if (chunks.length === 0) return null;
  cancelChunk(registry);
  registry.set(shadowRunAtom, {
    text,
    chunks,
    index: 0,
    takes: chunks.map(() => null),
    checkFailed: false,
  });
  return chunks[0] ?? null;
}

export function sayChunk(registry: AtomRegistry.AtomRegistry) {
  const run = registry.get(shadowRunAtom);
  if (run === null || currentChunk(run) === null) return;
  updateRun(registry, (known) => ({ ...known, checkFailed: false }));
  registry.set(capturedChunkAtom, run.index);
  resetCapture(registry);
  startListening(registry, { mode: 'manual', discardPreRoll: false, untilStopped: true });
}

export function stopChunk(registry: AtomRegistry.AtomRegistry) {
  stopListening(registry);
}

export function retryChunkTranscription(registry: AtomRegistry.AtomRegistry) {
  transcribeAgain(registry);
}

export function chunkAgain(registry: AtomRegistry.AtomRegistry) {
  updateRun(registry, (run) => ({ ...withTake(run, run.index, null), checkFailed: false }));
}

export function nextChunk(registry: AtomRegistry.AtomRegistry): string | null {
  cancelChunk(registry);
  updateRun(registry, (run) => ({ ...run, index: run.index + 1, checkFailed: false }));
  const run = registry.get(shadowRunAtom);
  return run === null ? null : currentChunk(run);
}

export function closeShadowing(registry: AtomRegistry.AtomRegistry) {
  cancelChunk(registry);
  registry.set(shadowRunAtom, null);
}

export function releaseShadowing(registry: AtomRegistry.AtomRegistry, text: string) {
  if (registry.get(shadowRunAtom)?.text === text) closeShadowing(registry);
}

const checkChunk = Effect.fn('checkShadowChunk')(function* (
  registry: AtomRegistry.AtomRegistry,
  index: number,
  transcript: string,
) {
  const chunk = registry.get(shadowRunAtom)?.chunks[index];
  if (chunk === undefined) return;
  const service = yield* ShadowAnswerService;
  const take = yield* service.checkChunk(chunk, transcript);
  updateRun(registry, (run) => withTake(run, index, { heard: transcript, take }));
});

export const shadowEffectsAtom = runtime.atom((get) => {
  const index = get(capturedChunkAtom);
  const transcript = get(transcriptAtom);
  if (index === null || transcript === '') return Effect.void;
  return checkChunk(get.registry, index, transcript).pipe(
    Effect.tapError(() =>
      Effect.sync(() => updateRun(get.registry, (run) => ({ ...run, checkFailed: true }))),
    ),
    Effect.ignore,
    Effect.ensuring(Effect.sync(() => cancelChunk(get.registry))),
  );
});

export const chunkCaptureViewAtom = Atom.make((get): ChunkCaptureView => {
  const capture = get(captureStateAtom);
  if (get(capturedChunkAtom) === null)
    return isCapturing(capture) ? { tag: 'busy' } : { tag: 'idle' };
  return captureView(capture);
});
