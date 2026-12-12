import { useAtomValue } from '@effect/atom-react';
import { evaNappingAtom, evaStageAtom } from '@/core/eva-growth';
import { ClaudeLoginNotice } from '@/features/claude-login';
import { LessonFrame, type LessonStepId } from '@/features/lesson-of-the-day';
import { Eva } from '@/shared/ui/eva';
import type { LessonScreenProps } from './types';

const STEPS_WITH_EVA: readonly LessonStepId[] = ['listen', 'talk', 'retell', 'result'];

export function LessonScreen({ view, isBusy, onSkip, onFinishLater, children }: LessonScreenProps) {
  const stage = useAtomValue(evaStageAtom);
  const isNapping = useAtomValue(evaNappingAtom);
  const showsEva = STEPS_WITH_EVA.includes(view.current);
  return (
    <LessonFrame isBusy={isBusy} onFinishLater={onFinishLater} onSkip={onSkip} view={view}>
      <ClaudeLoginNotice className="mx-auto max-w-3xl" />
      {showsEva && (
        <div className="mx-auto flex w-full max-w-3xl flex-col items-center gap-5">
          <Eva decorative mood={isNapping ? 'asleep' : 'happy'} size={120} stage={stage} />
          {children}
        </div>
      )}
      {!showsEva && children}
    </LessonFrame>
  );
}
