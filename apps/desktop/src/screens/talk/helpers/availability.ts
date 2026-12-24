import {
  practiceKeepsMicrophoneWarm,
  practiceStageIsWriting,
  type SessionDetails,
} from '@/core/practice-session';
import type { useTurn } from '@/features/talk-composer';

export function lockReason(
  isRecalling: boolean,
  isRetrying: boolean,
  isStageLocked: boolean,
  session: Pick<SessionDetails, 'isMistakePractice' | 'interview' | 'rolePlay'>,
): string | undefined {
  if (isRecalling) return 'Spoken phrase recall is in progress above.';
  if (isRetrying) return 'Re-speaking in progress. Finish or cancel it in the review.';
  if (!isStageLocked) return undefined;
  if (session.interview?.isFinished) {
    return session.rolePlay ? 'The role-play is complete.' : 'The interview is complete.';
  }
  return session.isMistakePractice
    ? 'Practice complete. Finish when you are ready.'
    : 'All original questions have been answered. Review this stage to continue.';
}

export function canHelp(session: SessionDetails, isOccupied: boolean): boolean {
  if (!practiceKeepsMicrophoneWarm(session)) return false;
  if (session.isMistakePractice || practiceStageIsWriting(session)) return false;
  return session.question !== '' && !isOccupied;
}

export function canTypeWord(session: SessionDetails, turn: TurnTag, isOccupied: boolean): boolean {
  if (isOccupied || session.question === '') return false;
  return turn !== 'thinking' && turn !== 'transcribing' && turn !== 'review';
}

export function hasRescue(session: SessionDetails): boolean {
  if (session.isMistakePractice || session.practiceMode === 'text_chat') return false;
  return session.practiceMode !== 'write_then_speak' || session.practicePhase === 'speaking';
}

export function offersRecall(session: SessionDetails): boolean {
  if (session.isMistakePractice || session.interview) return false;
  if (session.practiceMode !== 'voice' || session.practicePhase !== 'speaking') return false;
  return session.turnCount >= session.targetTurns;
}

type TurnTag = ReturnType<typeof useTurn>['state']['tag'];
