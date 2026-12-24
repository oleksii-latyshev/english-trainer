import { AsyncResult, type AtomRegistry } from 'effect/reactivity';
import { startListening } from '@/core/answer-capture';
import { microphoneSnapshotAtom } from '@/core/audio';
import { autoListenReady } from './auto-listen-ready';

export function listenAgain(registry: AtomRegistry.AtomRegistry) {
  const microphone = AsyncResult.getOrElse(registry.get(microphoneSnapshotAtom), () => null);
  if (microphone?.status === 'paused' || !autoListenReady(registry)) return;
  startListening(registry, { mode: 'auto', discardPreRoll: true });
}
