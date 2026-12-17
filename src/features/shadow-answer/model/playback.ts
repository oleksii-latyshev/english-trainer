import type { AtomRegistry } from 'effect/reactivity';
import { createPlayback } from '@/core/speech';

export const SLOWER_RATE = 0.7;

export function hearChunk(
  registry: AtomRegistry.AtomRegistry,
  chunk: string | null,
  rate?: number,
) {
  if (chunk !== null) createPlayback(registry).play(chunk, undefined, undefined, undefined, rate);
}

export function stopHearing(registry: AtomRegistry.AtomRegistry) {
  createPlayback(registry).stop();
}
