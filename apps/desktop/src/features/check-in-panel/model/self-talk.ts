import { Effect } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import { captureStateAtom, resetCapture, stopListening } from '@/core/answer-capture';
import { CHECK_IN, CheckInService, checkInRuntime } from '@/core/check-in';
import { ipcFailureMessage } from '@/core/ipc';
import { selfTalkClock } from '../helpers/self-talk-clock';
import type { SelfTalkState } from '../types';
import { answerWatcher } from './answer';

const FIND_FAILED = 'Eva could not look at this one. Please try again.';

export const selfTalkStateAtom = Atom.keepAlive(Atom.make<SelfTalkState>({ tag: 'speaking' }));

export function startSelfTalk(registry: AtomRegistry.AtomRegistry) {
  registry.set(selfTalkStateAtom, { tag: 'speaking' });
}

export const selfTalkClockAtom = Atom.make((get) => {
  const capture = get(captureStateAtom);
  return capture.tag === 'recording' ? selfTalkClock(capture.elapsedMs) : null;
});

export const selfTalkLimitAtom = Atom.make((get) => {
  if (get(selfTalkClockAtom)?.isOver) stopListening(get.registry);
});

export const findFixesAtom = Atom.keepAlive(
  checkInRuntime.fn(
    Effect.fn('findSelfTalkFixes')(function* (transcript: string, get: Atom.FnContext) {
      const { registry } = get;
      const service = yield* CheckInService;
      registry.set(selfTalkStateAtom, { tag: 'finding', transcript });
      resetCapture(registry);
      yield* service.selfTalk(transcript).pipe(
        Effect.map((result) =>
          registry.set(selfTalkStateAtom, { tag: 'done', transcript, fixes: result.fixes }),
        ),
        Effect.catch((failure) =>
          Effect.sync(() =>
            registry.set(selfTalkStateAtom, {
              tag: 'failed',
              transcript,
              message: ipcFailureMessage(failure, FIND_FAILED),
            }),
          ),
        ),
      );
    }),
    { reactivityKeys: CHECK_IN },
  ),
);

export const selfTalkWatcherAtom = answerWatcher((registry, transcript) => {
  if (registry.get(selfTalkStateAtom).tag === 'speaking') {
    registry.set(findFixesAtom, transcript);
  }
});
