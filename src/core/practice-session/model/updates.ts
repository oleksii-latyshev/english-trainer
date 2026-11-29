import type { AtomRegistry } from 'effect/reactivity';
import type { ConversationTurn } from '@/core/ipc';
import {
  advancePractice,
  reviseTurn,
  setTurnPending,
  updatePracticeClock,
} from '../helpers/practice-state';
import type { PracticeSession, PracticeState } from '../types';
import { practiceErrorAtom, practiceStateAtom } from './atoms';

export function acceptTurn(
  registry: AtomRegistry.AtomRegistry,
  sessionId: number,
  turn: Pick<ConversationTurn, 'question' | 'spoken_reply' | 'interview'>,
) {
  registry.update(practiceStateAtom, (state) => advancePractice(state, sessionId, turn));
}

export function reviseAcceptedTurn(
  registry: AtomRegistry.AtomRegistry,
  sessionId: number,
  turn: Pick<ConversationTurn, 'question' | 'spoken_reply' | 'interview'>,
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
