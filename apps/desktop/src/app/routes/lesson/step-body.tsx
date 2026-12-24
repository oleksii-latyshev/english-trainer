import { useNavigate } from '@tanstack/react-router';
import type { LessonStepId, LessonView } from '@/features/lesson-of-the-day';
import type { RetellFinished } from '@/features/retell-drill';
import { DebriefStep } from './debrief-step';
import { FixYesterdayStep } from './fix-yesterday-step';
import { ListenStep } from './listen-step';
import { LockInStep } from './lock-in-step';
import { PhrasesStep } from './phrases-step';
import { ResultStep } from './result-step';
import { RetellStep } from './retell-step';
import { TalkStep } from './talk-step';
import { WriteStep } from './write-step';

type Props = {
  view: LessonView;
  step: LessonStepId;
  isBusy: boolean;
  onDone: (step: LessonStepId) => void;
  onSkip: (step: LessonStepId) => void;
  onLeave: () => void;
  onRetellFinished: (finished: RetellFinished) => void;
  onRetellNext: () => void;
};

function isFixSkipped(view: LessonView): boolean {
  return view.steps.some((item) => item.step === 'fix_yesterday' && item.status === 'not_needed');
}

export function StepBody({
  view,
  step,
  isBusy,
  onDone,
  onSkip,
  onLeave,
  onRetellFinished,
  onRetellNext,
}: Props) {
  const navigate = useNavigate();
  const sessionId = view.session_id;
  switch (step) {
    case 'fix_yesterday':
      return <FixYesterdayStep onDone={() => onDone('fix_yesterday')} />;
    case 'phrases':
      return (
        <PhrasesStep
          nextLabel={view.length === 'long' ? 'Next: Listen' : 'Next: Talk'}
          onDone={() => onDone('phrases')}
        />
      );
    case 'listen':
      return (
        <ListenStep
          isBusy={isBusy}
          onDone={() => onDone('listen')}
          onSkip={() => onSkip('listen')}
        />
      );
    case 'talk':
      return <TalkStep isBusy={isBusy} isFixSkipped={isFixSkipped(view)} />;
    case 'debrief':
      return sessionId === null ? null : (
        <DebriefStep
          onLockIn={() => onDone('debrief')}
          phrases={view.phrases}
          sessionId={sessionId}
        />
      );
    case 'lock_in':
      return sessionId === null ? null : (
        <LockInStep onDone={() => onDone('lock_in')} onLeave={onLeave} sessionId={sessionId} />
      );
    case 'retell':
      return <RetellStep onFinished={onRetellFinished} onNext={onRetellNext} view={view} />;
    case 'write':
      return <WriteStep onDone={() => onDone('write')} onLeave={onLeave} />;
    case 'result':
      return (
        <ResultStep
          onDone={onLeave}
          onOpenDebrief={(id) =>
            void navigate({ to: '/conversations/$sessionId', params: { sessionId: String(id) } })
          }
          view={view}
        />
      );
  }
}
