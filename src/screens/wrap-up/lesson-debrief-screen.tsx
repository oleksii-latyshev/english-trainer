import { ClaudeLoginNotice } from '@/features/claude-login';
import { LessonDebrief } from '@/features/coaching-note';
import { TakeWord, useIsTaken } from '@/features/wrap-up';
import type { LessonDebriefScreenProps } from './types';

export function LessonDebriefScreen({
  sessionId,
  isStartingRun,
  onNext,
  onPractiseRule,
  onRehearse,
}: LessonDebriefScreenProps) {
  const isTaken = useIsTaken(sessionId);
  return (
    <div className="mx-auto flex w-full max-w-180 flex-col gap-4">
      <ClaudeLoginNotice />
      <LessonDebrief
        isStartingRun={isStartingRun}
        isTaken={isTaken}
        onLockIn={onNext}
        onNext={onNext}
        onPractiseRule={onPractiseRule}
        onRehearse={onRehearse}
        renderTake={(word) => <TakeWord sessionId={sessionId} word={word} />}
        sessionId={sessionId}
      />
    </div>
  );
}
