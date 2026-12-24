import type { SessionDetails } from '@/core/practice-session';
import type { WordTarget } from '../../types';

export const MAX_WORD_CHARS = 100;

export function wordTargetOf(session: SessionDetails | undefined): WordTarget | null {
  if (session === undefined) return null;
  return {
    sessionId: session.sessionId,
    sequence: session.turnCount + 1,
    question: session.question,
  };
}

export function isSameQuestion(left: WordTarget, right: WordTarget | null): boolean {
  return right !== null && left.sessionId === right.sessionId && left.sequence === right.sequence;
}
