import type { AtomRegistry } from 'effect/reactivity';
import {
  advancePractice,
  reviseTurn,
  setTurnPending,
  updatePracticeClock,
} from '../helpers/practice-state';
import type { AcceptedTurn, PracticeSession, PracticeState } from '../types';
import { practiceErrorAtom, practiceStateAtom } from './atoms';

export function acceptTurn(
  registry: AtomRegistry.AtomRegistry,
  sessionId: number,
  turn: AcceptedTurn,
) {
  registry.update(practiceStateAtom, (state) => advancePractice(state, sessionId, turn));
}

export function reviseAcceptedTurn(
  registry: AtomRegistry.AtomRegistry,
  sessionId: number,
  turn: AcceptedTurn,
) {
  registry.update(practiceStateAtom, (state) => reviseTurn(state, sessionId, turn));
}

export function markTurnPending(registry: AtomRegistry.AtomRegistry, isPending: boolean) {
  registry.update(practiceStateAtom, (state) => setTurnPending(state, isPending));
}

export function dismissSummary(registry: AtomRegistry.AtomRegistry) {
  registry.update(
    practiceStateAtom,
    (state): PracticeState => (state.tag === 'completed' ? { tag: 'idle' } : state),
  );
}

export function applyClockSnapshot(registry: AtomRegistry.AtomRegistry, session: PracticeSession) {
  registry.update(practiceStateAtom, (state) =>
    updatePracticeClock(state, session, performance.now()),
  );
}

export function reportPracticeError(registry: AtomRegistry.AtomRegistry, message: string) {
  registry.set(practiceErrorAtom, message);
}
