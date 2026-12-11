import { useNavigate } from '@tanstack/react-router';
import { LessonDebriefScreen } from '@/screens/wrap-up';
import { rehearseLocation } from '../rehearse';
import { usePractiseRule } from '../wrap-up/use-practise-rule';

type Props = {
  sessionId: number;
  onLockIn: () => void;
};

export function DebriefStep({ sessionId, onLockIn }: Props) {
  const navigate = useNavigate();
  const practise = usePractiseRule();
  return (
    <LessonDebriefScreen
      isStartingRun={practise.isStartingRun}
      onNext={onLockIn}
      onPractiseRule={practise.onPractiseRule}
      onRehearse={(id) => void navigate(rehearseLocation(id))}
      sessionId={sessionId}
    />
  );
}
