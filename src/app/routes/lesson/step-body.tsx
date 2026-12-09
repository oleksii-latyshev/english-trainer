import { useNavigate } from '@tanstack/react-router';
import { LessonResult, type LessonStepId, type LessonView } from '@/features/lesson-of-the-day';
import type { RetellFinished } from '@/features/retell-drill';
import { DebriefStep } from './debrief-step';
import { LockInStep } from './lock-in-step';
import { RetellStep } from './retell-step';
import { TalkStep } from './talk-step';
import { WarmupStep } from './warmup-step';

type Props = {
  view: LessonView;
  step: LessonStepId;
  isBusy: boolean;
  onDone: (step: LessonStepId) => void;
  onLeave: () => void;
  onRetellFinished: (finished: RetellFinished) => void;
  onRetellNext: () => void;
};

function isWarmupSkipped(view: LessonView): boolean {
  return view.steps.some((item) => item.step === 'warmup' && item.status === 'not_needed');
}

export function StepBody({
  view,
  step,
  isBusy,
  onDone,
  onLeave,
  onRetellFinished,
  onRetellNext,
}: Props) {
  const navigate = useNavigate();
  const sessionId = view.session_id;
  switch (step) {
    case 'warmup':
      return <WarmupStep onDone={() => onDone('warmup')} />;
    case 'talk':
      return <TalkStep isBusy={isBusy} isWarmupSkipped={isWarmupSkipped(view)} />;
    case 'debrief':
      return sessionId === null ? null : (
        <DebriefStep onLeave={onLeave} onLockIn={() => onDone('debrief')} sessionId={sessionId} />
      );
    case 'lock_in':
      return sessionId === null ? null : (
        <LockInStep onDone={() => onDone('lock_in')} onLeave={onLeave} sessionId={sessionId} />
      );
    case 'retell':
      return <RetellStep onFinished={onRetellFinished} onNext={onRetellNext} view={view} />;
    case 'result':
      return (
        <LessonResult
          onDone={onLeave}
          onOpenDebrief={(id) =>
            void navigate({ to: '/conversations/$sessionId', params: { sessionId: String(id) } })
          }
          view={view}
        />
      );
  }
}
