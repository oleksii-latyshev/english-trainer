import { AsyncResult, Atom, type AtomRegistry } from 'effect/reactivity';
import { cancelListening, captureStateAtom } from '@/core/answer-capture';
import { microphoneSnapshotAtom } from '@/core/audio';
import { finishPracticeAtom } from '@/core/practice-session';
import { speechStateAtom } from '@/core/speech';
import { listenAgain } from './listen-again';
import { pauseWarmMicrophone, resumeMicrophone } from './microphone-controls';

const CLOSED: readonly string[] = ['off', 'paused', 'error'];
const EVA_AUDIBLE: readonly string[] = ['starting', 'speaking', 'paused'];

const isUnmutingAtom = Atom.keepAlive(Atom.make(false));

function dropOpenRecording(registry: AtomRegistry.AtomRegistry) {
  const { tag } = registry.get(captureStateAtom);
  if (tag === 'requesting' || tag === 'recording') cancelListening(registry);
}

export function muteCall(registry: AtomRegistry.AtomRegistry) {
  dropOpenRecording(registry);
  registry.set(isUnmutingAtom, false);
  pauseWarmMicrophone(registry);
}

export function unmuteCall(registry: AtomRegistry.AtomRegistry) {
  registry.set(isUnmutingAtom, true);
  resumeMicrophone(registry);
}

export function endCall(registry: AtomRegistry.AtomRegistry) {
  dropOpenRecording(registry);
  registry.set(finishPracticeAtom, undefined);
}

export const listenAfterUnmuteAtom = Atom.make((get) => {
  const { registry } = get;
  const microphone = AsyncResult.getOrElse(get(microphoneSnapshotAtom), () => null);
  const isUnmuting = get(isUnmutingAtom);
  if (!isUnmuting || microphone === null || CLOSED.includes(microphone.status)) return;
  registry.set(isUnmutingAtom, false);
  if (registry.get(captureStateAtom).tag !== 'idle') return;
  if (EVA_AUDIBLE.includes(registry.get(speechStateAtom).tag)) return;
  listenAgain(registry);
});
