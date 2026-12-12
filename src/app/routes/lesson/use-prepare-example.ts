import { useAtomSet, useAtomValue } from '@effect/atom-react';
import { useEffect, useRef } from 'react';
import type { LessonView } from '@/features/lesson-of-the-day';
import { prepareModelAnswerAtom } from '@/features/model-answer';
import { practiceSelectionAtom, toPracticeOptions } from '@/features/practice-setup';

const STEPS_BEFORE_TALK: readonly LessonView['current'][] = ['fix_yesterday', 'phrases', 'listen'];

export function usePrepareExample(view: LessonView | null) {
  const selection = useAtomValue(practiceSelectionAtom);
  const prepare = useAtomSet(prepareModelAnswerAtom);
  const hasPrepared = useRef(false);
  const isNeeded =
    view !== null && view.length === 'long' && STEPS_BEFORE_TALK.includes(view.current);
  useEffect(() => {
    if (!isNeeded || hasPrepared.current) return;
    hasPrepared.current = true;
    const options = toPracticeOptions(selection);
    prepare({ topicId: options.topic_id, topicCustom: options.topic_custom });
  }, [isNeeded, prepare, selection]);
}
