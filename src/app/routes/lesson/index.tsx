import { useAtom, useAtomValue } from '@effect/atom-react';
import { Navigate, useNavigate } from '@tanstack/react-router';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { useState } from 'react';
import {
  completeLessonStepAtom,
  type LessonStepId,
  lessonAtom,
  skipLessonStepAtom,
} from '@/features/lesson-of-the-day';
import type { RetellFinished } from '@/features/retell-drill';
import { LessonScreen } from '@/screens/lesson';
import { Notice } from '@/shared/ui/notice';
import { StepBody } from './step-body';
import { usePrepareExample } from './use-prepare-example';

export function LessonRoute() {
  const navigate = useNavigate();
  const loaded = useAtomValue(lessonAtom);
  const [completing, complete] = useAtom(completeLessonStepAtom);
  const [skipping, skip] = useAtom(skipLessonStepAtom);
  const [isRetellResultOpen, setIsRetellResultOpen] = useState(false);
  const isBusy = AsyncResult.isWaiting(completing) || AsyncResult.isWaiting(skipping);
  const lesson = AsyncResult.value(loaded);
  const view = Option.isSome(lesson) ? lesson.value : null;
  usePrepareExample(view);

  if (view === null) {
    if (AsyncResult.isFailure(loaded)) {
      return (
        <Notice className="mx-auto max-w-130" role="alert" tone="warn">
          Could not open today’s lesson. Go back to Talk and try again.
        </Notice>
      );
    }
    if (AsyncResult.isWaiting(loaded)) {
      return (
        <p className="text-caption text-muted m-0 text-center" role="status">
          Opening your lesson…
        </p>
      );
    }
    return <Navigate replace to="/" />;
  }

  const step: LessonStepId =
    view.current === 'result' && isRetellResultOpen ? 'retell' : view.current;

  function finishRetell(finished: RetellFinished) {
    setIsRetellResultOpen(true);
    complete({
      step: 'retell',
      sessionId: finished.sessionId,
      wordsPerMinute: finished.wordsPerMinute,
    });
  }

  return (
    <LessonScreen
      isBusy={isBusy}
      onFinishLater={() => void navigate({ to: '/' })}
      onSkip={() =>
        view.current === 'debrief' ? complete({ step: 'debrief' }) : skip(view.current)
      }
      view={view}
    >
      <StepBody
        isBusy={isBusy}
        onDone={(finished) => complete({ step: finished })}
        onSkip={(skipped) => skip(skipped)}
        onLeave={() => void navigate({ to: '/' })}
        onRetellFinished={finishRetell}
        onRetellNext={() => setIsRetellResultOpen(false)}
        step={step}
        view={view}
      />
    </LessonScreen>
  );
}
