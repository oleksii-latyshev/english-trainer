import { Atom, type AtomRegistry } from 'effect/reactivity';
import {
  type CaptureView,
  capturedTranscript,
  captureStateAtom,
  captureView,
  startListening,
  stopListening,
  transcribeAgain,
} from '@/core/answer-capture';
import { talkClock } from '../helpers/talk-clock';

export const answerViewAtom = Atom.make((get): CaptureView => captureView(get(captureStateAtom)));

export const answerClockAtom = Atom.make((get) => {
  const capture = get(captureStateAtom);
  return capture.tag === 'recording' ? talkClock(capture.elapsedMs, null).label : null;
});

export function toggleAnswer(registry: AtomRegistry.AtomRegistry, untilStopped: boolean) {
  if (registry.get(captureStateAtom).tag === 'recording') {
    stopListening(registry);
    return;
  }
  startListening(registry, { mode: 'manual', discardPreRoll: false, untilStopped });
}

export function retryTranscription(registry: AtomRegistry.AtomRegistry) {
  transcribeAgain(registry);
}

export function answerWatcher(handle: (registry: AtomRegistry.AtomRegistry, text: string) => void) {
  return Atom.make((get) => {
    const text = capturedTranscript(get(captureStateAtom));
    if (text !== '') handle(get.registry, text);
  });
}
