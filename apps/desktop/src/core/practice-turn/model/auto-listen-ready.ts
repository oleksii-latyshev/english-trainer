import type { AtomRegistry } from 'effect/reactivity';
import { canChangeSession, captureStateAtom } from '@/core/answer-capture';
import {
  canSendPracticeStage,
  practiceStageUsesAudio,
  practiceStateAtom,
} from '@/core/practice-session';
import { turnLockAtom } from './state';

export function autoListenReady(registry: AtomRegistry.AtomRegistry): boolean {
  const state = registry.get(practiceStateAtom);
  if (state.tag !== 'active') return false;
  return (
    practiceStageUsesAudio(state) &&
    canSendPracticeStage(state) &&
    !registry.get(turnLockAtom) &&
    canChangeSession(registry.get(captureStateAtom))
  );
}
