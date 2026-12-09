import type { ReactNode } from 'react';
import { Button } from '@/shared/ui/button';
import { skipLabel } from '../../helpers/lesson-copy';
import { stripItems } from '../../helpers/lesson-steps';
import type { LessonView } from '../../types';
import { StepStrip } from '../step-strip';

type Props = {
  view: LessonView;
  onSkip: () => void;
  onFinishLater: () => void;
  isBusy: boolean;
  children: ReactNode;
};

export function LessonFrame({ view, onSkip, onFinishLater, isBusy, children }: Props) {
  const isResult = view.current === 'result';
  return (
    <div className="mx-auto flex h-full min-h-0 w-full max-w-270 flex-col gap-5">
      <header className="flex flex-col gap-3">
        <div className="flex items-center justify-between gap-3">
          <p className="text-caption text-faint m-0 font-semibold">Lesson of the day</p>
          {!isResult && (
            <nav aria-label="Lesson controls" className="flex gap-1">
              <Button disabled={isBusy} onClick={onSkip} size="sm" tone="ghost">
                {skipLabel(view.current)}
              </Button>
              <Button onClick={onFinishLater} size="sm" tone="ghost">
                Finish later
              </Button>
            </nav>
          )}
        </div>
        <StepStrip items={stripItems(view)} />
      </header>
      <div className="flex min-h-0 flex-1 flex-col">{children}</div>
    </div>
  );
}
