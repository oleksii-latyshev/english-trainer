import { Effect } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import { captureStateAtom, isCapturing, startListening } from '@/core/answer-capture';
import { conversationFlowAtom } from '@/core/conversation-flow';
import { practiceStateAtom, sessionDetails } from '@/core/practice-session';
import { PLANNING_PAUSE_SECONDS, remainingPauseSeconds } from '../helpers/pause-countdown';
import { autoListenReady } from './auto-listen-ready';
import { turnRuntime } from './runtime';
import { generationAtom, planningAtom } from './state';

const TICK = '250 millis';

export const planningPauseStartAtom = Atom.keepAlive(Atom.make<number | null>(null));

export const planningPauseSecondsAtom = Atom.keepAlive(Atom.make(0));

export function wantsPlanningPause(registry: AtomRegistry.AtomRegistry): boolean {
  if (!registry.get(conversationFlowAtom).planningPause) return false;
  return sessionDetails(registry.get(practiceStateAtom))?.isMistakePractice !== true;
}

export function beginPlanningPause(registry: AtomRegistry.AtomRegistry) {
  registry.set(planningPauseStartAtom, Date.now());
  registry.set(planningPauseSecondsAtom, PLANNING_PAUSE_SECONDS);
  registry.set(planningAtom, true);
}

export function cancelPlanningPause(registry: AtomRegistry.AtomRegistry) {
  if (registry.get(planningPauseStartAtom) === null) return;
  registry.set(planningPauseStartAtom, null);
  registry.set(planningPauseSecondsAtom, 0);
  registry.set(planningAtom, false);
}

export function endPlanningPause(registry: AtomRegistry.AtomRegistry) {
  if (registry.get(planningPauseStartAtom) === null) return;
  cancelPlanningPause(registry);
  if (autoListenReady(registry)) startListening(registry, { mode: 'auto', discardPreRoll: false });
}

export const planningPauseTickAtom = turnRuntime.atom((get) => {
  const startedAt = get(planningPauseStartAtom);
  if (startedAt === null) return Effect.void;
  const { registry } = get;
  return Effect.gen(function* () {
    let remaining = remainingPauseSeconds(startedAt, Date.now());
    registry.set(planningPauseSecondsAtom, remaining);
    while (remaining > 0) {
      yield* Effect.sleep(TICK);
      remaining = remainingPauseSeconds(startedAt, Date.now());
      registry.set(planningPauseSecondsAtom, remaining);
    }
    endPlanningPause(registry);
  });
});

export const planningPauseGuardAtom = Atom.make((get) => {
  get(generationAtom);
  if (isCapturing(get(captureStateAtom))) cancelPlanningPause(get.registry);
});
