import { Data, Duration, Effect } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import {
  type CaptureState,
  captureStateAtom,
  resetCapture,
  startListening,
  stopListening,
} from '@/core/answer-capture';
import { ipcFailureMessage, type RetellRoundInput } from '@/core/ipc';
import { createPlayback } from '@/core/speech';
import { NO_PAUSES, trackPause } from '../helpers/pause-tracker';
import {
  announcement,
  type RoundNumber,
  type RoundPlan,
  roundLimitMs,
  rounds as roundsOf,
} from '../helpers/round-plan';
import { RetellService } from '../services/retell-service';
import type { DrillRun, RetellFailure } from '../types';
import { earlyStopAtom, IDLE_PHASE, phaseAtom } from './atoms';
import { runtime } from './runtime';

const TICK = Duration.millis(100);
const ANNOUNCEMENT_TIMEOUT_MS = 20_000;
const FINISH_FAILED = 'Could not save your retelling. Please try again.';

class DrillFailure extends Data.TaggedError('DrillFailure')<{ readonly message: string }> {}

function announce(registry: AtomRegistry.AtomRegistry, text: string) {
  return Effect.callback<void>((resume) => {
    const playback = createPlayback(registry);
    const timer = setTimeout(() => resume(Effect.void), ANNOUNCEMENT_TIMEOUT_MS);
    playback.play(text, undefined, () => resume(Effect.void));
    return Effect.sync(() => {
      clearTimeout(timer);
      playback.stop();
    });
  });
}

function waitForCapture(
  registry: AtomRegistry.AtomRegistry,
  isWanted: (state: CaptureState) => boolean,
) {
  return Effect.callback<CaptureState>((resume) => {
    const cancel = registry.subscribe(
      captureStateAtom,
      (state) => {
        if (isWanted(state)) resume(Effect.succeed(state));
      },
      { immediate: true },
    );
    return Effect.sync(cancel);
  });
}

function problemOf(state: CaptureState): string {
  if (state.tag === 'error') return state.failure?.message ?? state.message;
  if (state.tag === 'ready') return state.failure?.message ?? '';
  return '';
}

function transcriptOf(state: CaptureState): Effect.Effect<string, DrillFailure> {
  if (state.tag === 'transcript') return Effect.succeed(state.text.trim());
  const heardNothing =
    state.tag === 'idle' || (state.tag === 'error' && state.failure?.kind === 'record_again');
  if (heardNothing) return Effect.succeed('');
  return Effect.fail(
    new DrillFailure({ message: problemOf(state) || 'The recording could not be read.' }),
  );
}

const recordRound = Effect.fn('recordRetellRound')(function* (
  registry: AtomRegistry.AtomRegistry,
  plan: RoundPlan,
  round: RoundNumber,
) {
  const limitMs = roundLimitMs(plan, round);
  registry.set(earlyStopAtom, false);
  startListening(registry, { mode: 'manual', discardPreRoll: true, untilStopped: true });
  const started = yield* waitForCapture(
    registry,
    (state) => state.tag === 'recording' || state.tag === 'error',
  );
  if (started.tag === 'error') return yield* new DrillFailure({ message: problemOf(started) });
  const startedAtMs = performance.now();
  let elapsedMs = 0;
  let pauses = NO_PAUSES;
  while (elapsedMs < limitMs && !registry.get(earlyStopAtom)) {
    registry.set(phaseAtom, { tag: 'recording', round, plan, elapsedMs, limitMs });
    yield* Effect.sleep(TICK);
    elapsedMs = Math.min(limitMs, performance.now() - startedAtMs);
    const state = registry.get(captureStateAtom);
    if (state.tag !== 'recording') {
      return yield* new DrillFailure({ message: problemOf(state) || 'The recording stopped.' });
    }
    pauses = trackPause(pauses, elapsedMs, state.level);
  }
  registry.set(phaseAtom, { tag: 'transcribing', round, plan });
  stopListening(registry);
  const ended = yield* waitForCapture(
    registry,
    (state) =>
      state.tag !== 'recording' && state.tag !== 'stopping' && state.tag !== 'transcribing',
  );
  const transcript = yield* transcriptOf(ended);
  const taken: RetellRoundInput = {
    transcript,
    duration_ms: Math.round(elapsedMs),
    long_pauses: pauses.longPauses,
  };
  return taken;
});

const drill = Effect.fn('retellDrill')(function* (
  registry: AtomRegistry.AtomRegistry,
  { prompt, plan }: DrillRun,
) {
  const service = yield* RetellService;
  const rounds: RetellRoundInput[] = [];
  for (const round of roundsOf(plan)) {
    registry.set(phaseAtom, { tag: 'announcing', round, plan });
    yield* announce(registry, announcement(plan, round, prompt));
    rounds.push(yield* recordRound(registry, plan, round));
  }
  registry.set(phaseAtom, { tag: 'saving' });
  const outcome = yield* service.finish(prompt, rounds);
  registry.set(phaseAtom, { tag: 'done', outcome, prompt });
});

function failureMessage(failure: DrillFailure | RetellFailure): string {
  return failure._tag === 'DrillFailure'
    ? failure.message
    : ipcFailureMessage(failure, FINISH_FAILED);
}

function resetDrill(registry: AtomRegistry.AtomRegistry) {
  resetCapture(registry);
  createPlayback(registry).stop();
  registry.set(earlyStopAtom, false);
  registry.set(phaseAtom, IDLE_PHASE);
}

export const runDrillAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('runRetelling')(function* (run: DrillRun, get: Atom.FnContext) {
      const { registry } = get;
      yield* drill(registry, run).pipe(
        Effect.catch((failure) =>
          Effect.sync(() => {
            resetCapture(registry);
            registry.set(phaseAtom, { tag: 'failed', message: failureMessage(failure) });
          }),
        ),
        Effect.onInterrupt(() => Effect.sync(() => resetDrill(registry))),
      );
    }),
  ),
);

export function finishRoundEarly(registry: AtomRegistry.AtomRegistry) {
  registry.set(earlyStopAtom, true);
}

export function leaveDrill(registry: AtomRegistry.AtomRegistry) {
  registry.set(runDrillAtom, Atom.Interrupt);
  resetDrill(registry);
}

export const drillGuardAtom = Atom.make((get) => {
  get.addFinalizer(() => leaveDrill(get.registry));
  return null;
});
