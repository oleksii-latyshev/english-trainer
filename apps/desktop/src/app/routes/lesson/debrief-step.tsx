import { useNavigate } from '@tanstack/react-router';
import type { LessonView } from '@/features/lesson-of-the-day';
import { LessonDebriefScreen } from '@/screens/wrap-up';
import { rehearseLocation } from '../rehearse';
import { usePractiseRule } from '../wrap-up/use-practise-rule';

type Props = {
  sessionId: number;
  phrases: LessonView['phrases'];
  onLockIn: () => void;
};

export function DebriefStep({ sessionId, phrases, onLockIn }: Props) {
  const navigate = useNavigate();
  const practise = usePractiseRule();
  return (
    <LessonDebriefScreen
      isStartingRun={practise.isStartingRun}
      onNext={onLockIn}
      onPractiseRule={practise.onPractiseRule}
      onRehearse={(id) => void navigate(rehearseLocation(id))}
      phrases={phrases}
      sessionId={sessionId}
    />
  );
}
