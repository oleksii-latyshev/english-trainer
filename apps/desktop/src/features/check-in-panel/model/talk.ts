import { Duration, Effect, Exit, Stream } from 'effect';
import { AsyncResult, Atom, type AtomRegistry } from 'effect/reactivity';
import { captureStateAtom } from '@/core/answer-capture';
import { finishCheckInAtom } from '@/core/check-in';
import {
  finishPracticeAtom,
  PracticeSessions,
  practiceErrorAtom,
  practiceSessionRuntime,
  practiceStateAtom,
  sessionClockAtom,
  sessionDetailsAtom,
  startPracticeAtom,
} from '@/core/practice-session';
import { practiceTurnEffectsAtom, sendTurn, spokenTurn, turnRuntime } from '@/core/practice-turn';
import { elapsedTalkMs, talkClock } from '../helpers/talk-clock';
import type { Bubble, TalkKind } from '../types';
import { answerWatcher } from './answer';

const TALK_SECONDS = 120;
const CHECK_FAILED = 'Could not check for an open conversation. Please try again.';

const talkKindAtom = Atom.keepAlive(Atom.make<TalkKind>('talk'));

export const talkOwnerAtom = Atom.keepAlive(Atom.make(false));

export const talkBlockedAtom = Atom.keepAlive(Atom.make(false));

export const talkBubblesAtom = Atom.keepAlive(Atom.make<readonly Bubble[]>([]));

export const talkRetryTextAtom = Atom.keepAlive(Atom.make<string | null>(null));

const talkSendingAtom = Atom.keepAlive(Atom.make(false));

const secondTickAtom = Atom.make(
  Stream.tick(Duration.seconds(1)).pipe(Stream.map(() => performance.now())),
);

export const talkClockAtom = Atom.make((get) => {
  const session = get(sessionDetailsAtom);
  if (session === undefined) return null;
  const now = AsyncResult.getOrElse(get(secondTickAtom), () => performance.now());
  return talkClock(
    elapsedTalkMs(session.activeDurationMs, session.clockSnapshotAtMs, session.isClockRunning, now),
    session.durationGoalSeconds,
  );
});

function startOptions(kind: TalkKind) {
  return {
    topic_id: 'daily_life',
    topic_custom: null,
    duration_goal_seconds: TALK_SECONDS,
    practice_mode: 'voice',
    ...(kind === 'focus' ? { steer_to_rule: true } : {}),
  } as const;
}

function addBubbles(registry: AtomRegistry.AtomRegistry, added: readonly Omit<Bubble, 'id'>[]) {
  registry.update(talkBubblesAtom, (bubbles) => [
    ...bubbles,
    ...added.map((bubble, index) => ({ ...bubble, id: bubbles.length + index })),
  ]);
}

export function isTalkLive(state: { readonly tag: string }): boolean {
  return state.tag === 'active' || state.tag === 'waiting' || state.tag === 'finishing';
}

export const startTalkAtom = Atom.keepAlive(
  practiceSessionRuntime.fn(
    Effect.fn('startCheckInTalk')(function* (kind: TalkKind, get: Atom.FnContext) {
      const { registry } = get;
      const state = registry.get(practiceStateAtom);
      registry.set(talkKindAtom, kind);
      if (registry.get(talkOwnerAtom) && isTalkLive(state)) return;
      registry.set(practiceErrorAtom, '');
      registry.set(talkBlockedAtom, false);
      const sessions = yield* PracticeSessions;
      const open = yield* Effect.exit(sessions.active);
      if (Exit.isFailure(open)) {
        registry.set(practiceErrorAtom, CHECK_FAILED);
        return;
      }
      if (open.value !== null) {
        registry.set(talkBlockedAtom, true);
        return;
      }
      registry.set(talkOwnerAtom, false);
      registry.set(talkBubblesAtom, []);
      registry.set(talkRetryTextAtom, null);
      registry.set(practiceStateAtom, { tag: 'idle' });
      yield* get.setResult(startPracticeAtom, startOptions(kind));
      const started = registry.get(practiceStateAtom);
      if (started.tag !== 'active') return;
      registry.set(talkOwnerAtom, true);
      addBubbles(registry, [{ from: 'eva', text: started.question }]);
    }),
  ),
);

export const finishTalkAtom = Atom.keepAlive(
  practiceSessionRuntime.fn(
    Effect.fn('finishCheckInTalk')(function* (_: undefined, get: Atom.FnContext) {
      const { registry } = get;
      yield* get.setResult(finishPracticeAtom, undefined);
      if (registry.get(practiceStateAtom).tag === 'completed') {
        registry.set(finishCheckInAtom, undefined);
      }
    }),
  ),
);

const answerTalkAtom = Atom.keepAlive(
  turnRuntime.fn(
    Effect.fn('answerCheckInTalk')(function* (text: string, get: Atom.FnContext) {
      const { registry } = get;
      if (registry.get(talkSendingAtom)) return;
      registry.set(talkSendingAtom, true);
      registry.set(talkRetryTextAtom, text);
      const capture = registry.get(captureStateAtom);
      const recordingMs = capture.tag === 'transcript' ? capture.durationMs : 0;
      const exit = yield* Effect.exit(
        sendTurn(registry, { text, source: 'voice', recordingMs }),
      ).pipe(Effect.ensuring(Effect.sync(() => registry.set(talkSendingAtom, false))));
      if (Exit.isFailure(exit)) return;
      registry.set(talkRetryTextAtom, null);
      addBubbles(registry, [
        { from: 'you', text },
        { from: 'eva', text: spokenTurn(exit.value) },
      ]);
    }),
  ),
);

export function sendTalkAnswer(registry: AtomRegistry.AtomRegistry, text: string) {
  registry.set(answerTalkAtom, text);
}

const talkAnswerWatcherAtom = answerWatcher((registry, text) => {
  if (registry.get(practiceStateAtom).tag === 'active') sendTalkAnswer(registry, text);
});

export const talkEffectsAtom = Atom.make((get) => {
  get.mount(practiceTurnEffectsAtom);
  get.mount(sessionClockAtom);
  get.mount(talkAnswerWatcherAtom);
});
