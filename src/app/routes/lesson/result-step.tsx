import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { LessonResult, type LessonView } from '@/features/lesson-of-the-day';
import { listenNote, modelAnswerAtom } from '@/features/model-answer';

type Props = { view: LessonView; onOpenDebrief: (sessionId: number) => void; onDone: () => void };

function LongResult(props: Props) {
  const answer = AsyncResult.value(useAtomValue(modelAnswerAtom));
  const isListenDone = props.view.steps.some(
    (item) => item.step === 'listen' && item.status === 'done',
  );
  return (
    <LessonResult
      {...props}
      listenNote={Option.isSome(answer) ? listenNote(answer.value, isListenDone) : undefined}
    />
  );
}

export function ResultStep(props: Props) {
  return props.view.length === 'long' ? <LongResult {...props} /> : <LessonResult {...props} />;
}
