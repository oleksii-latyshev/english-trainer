import { useAtom, useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { cardCopy } from '../../helpers/lesson-copy';
import { lessonAtom, startLessonAtom } from '../../model/atoms';

type Props = { onOpen: () => void };

export function LessonCard({ onOpen }: Props) {
  const loaded = AsyncResult.value(useAtomValue(lessonAtom));
  const [starting, start] = useAtom(startLessonAtom);
  if (Option.isNone(loaded)) return null;
  const lesson = loaded.value;
  const copy = cardCopy(lesson);
  return (
    <GlassPanel
      aria-label="Lesson of the day"
      className="max-rail:flex-wrap flex w-full max-w-130 items-center gap-4 px-4.5 py-4"
    >
      <div className="flex min-w-0 flex-1 flex-col gap-1 text-left">
        <h2 className={`text-body m-0 font-bold ${copy.isDone ? 'text-ok-text' : ''}`}>
          {copy.title}
        </h2>
        <p className="text-caption text-muted m-0">{copy.detail}</p>
      </div>
      <Button
        onClick={lesson === null ? () => start(onOpen) : onOpen}
        pending={AsyncResult.isWaiting(starting)}
        tone={copy.isDone ? 'secondary' : 'primary'}
      >
        {copy.action}
      </Button>
    </GlassPanel>
  );
}
