import { describe, expect, it } from 'bun:test';
import { Effect, Layer } from 'effect';
import { AtomRegistry } from 'effect/reactivity';
import { captureStateAtom } from '@/core/answer-capture';
import { conversationFlowAtom, DEFAULT_CONVERSATION_FLOW } from '@/core/conversation-flow';
import { type PracticeState, practiceStateAtom } from '@/core/practice-session';
import { aSessionDetails } from '@/core/practice-session/tests/builders';
import { installFakeLocalStorage } from '@/shared/testing/fake-local-storage';
import { PLANNING_PAUSE_SECONDS } from '../helpers/pause-countdown';
import { autoListenAtom, stageResetAtom } from '../model/effects';
import {
  endPlanningPause,
  planningPauseGuardAtom,
  planningPauseSecondsAtom,
  planningPauseStartAtom,
  planningPauseTickAtom,
} from '../model/planning-pause';
import { turnRuntime } from '../model/runtime';
import { generationAtom, planningAtom, replyEndedAtom } from '../model/state';
import { PracticeTurns } from '../services/practice-turn-service';

installFakeLocalStorage();

const fakeTurns = Layer.succeed(PracticeTurns, {
  send: () => Effect.never,
  cancel: () => Effect.succeed(false),
});

function voiceSession(overrides: Parameters<typeof aSessionDetails>[0] = {}): PracticeState {
  return { tag: 'active', ...aSessionDetails({ practiceMode: 'voice', ...overrides }) };
}

function opened(planningPause: boolean, state: PracticeState = voiceSession()) {
  const registry = AtomRegistry.make({ initialValues: [[turnRuntime.layer, fakeTurns]] });
  registry.mount(practiceStateAtom);
  registry.mount(conversationFlowAtom);
  registry.mount(generationAtom);
  registry.mount(replyEndedAtom);
  registry.mount(planningAtom);
  registry.mount(captureStateAtom);
  registry.mount(planningPauseStartAtom);
  registry.mount(planningPauseSecondsAtom);
  registry.set(practiceStateAtom, state);
  registry.set(conversationFlowAtom, { ...DEFAULT_CONVERSATION_FLOW, planningPause });
  registry.mount(stageResetAtom);
  registry.mount(autoListenAtom);
  registry.mount(planningPauseTickAtom);
  registry.mount(planningPauseGuardAtom);
  return registry;
}

function replyEnds(registry: AtomRegistry.AtomRegistry) {
  registry.set(generationAtom, 1);
  registry.set(replyEndedAtom, 1);
}

async function until(check: () => boolean) {
  for (let attempt = 0; attempt < 400; attempt += 1) {
    if (check()) return;
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
  throw new Error('the pause never reached the expected state');
}

describe('the planning pause', () => {
  it('opens when Eva has finished and the setting is on', () => {
    const registry = opened(true);
    replyEnds(registry);
    expect(registry.get(planningAtom)).toBe(true);
    expect(registry.get(planningPauseStartAtom)).not.toBeNull();
    expect(registry.get(planningPauseSecondsAtom)).toBe(PLANNING_PAUSE_SECONDS);
  });

  it('stays out of the way when the setting is off', () => {
    const registry = opened(false);
    replyEnds(registry);
    expect(registry.get(planningAtom)).toBe(false);
    expect(registry.get(planningPauseStartAtom)).toBeNull();
  });

  it('does not open in mistake practice', () => {
    const registry = opened(true, voiceSession({ isMistakePractice: true }));
    replyEnds(registry);
    expect(registry.get(planningPauseStartAtom)).toBeNull();
  });

  it('closes on Speak now', () => {
    const registry = opened(true);
    replyEnds(registry);
    endPlanningPause(registry);
    expect(registry.get(planningAtom)).toBe(false);
    expect(registry.get(planningPauseStartAtom)).toBeNull();
    expect(registry.get(planningPauseSecondsAtom)).toBe(0);
  });

  it('closes by itself when the time is up', async () => {
    const registry = opened(true);
    replyEnds(registry);
    registry.set(planningPauseStartAtom, Date.now() - (PLANNING_PAUSE_SECONDS * 1000 - 100));
    await until(() => registry.get(planningPauseStartAtom) === null);
    expect(registry.get(planningAtom)).toBe(false);
  });

  it('closes when the learner starts recording', () => {
    const registry = opened(true);
    replyEnds(registry);
    registry.set(captureStateAtom, { tag: 'requesting' });
    expect(registry.get(planningPauseStartAtom)).toBeNull();
    expect(registry.get(planningAtom)).toBe(false);
  });

  it('closes when the session changes', () => {
    const registry = opened(true);
    replyEnds(registry);
    registry.set(practiceStateAtom, voiceSession({ sessionId: 8 }));
    expect(registry.get(planningPauseStartAtom)).toBeNull();
    expect(registry.get(planningAtom)).toBe(false);
  });
});
