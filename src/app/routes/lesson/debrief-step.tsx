import { useNavigate } from '@tanstack/react-router';
import { WrapUpScreen } from '@/screens/wrap-up';
import { rehearseLocation } from '../rehearse';
import { usePractiseRule } from '../wrap-up/use-practise-rule';

type Props = {
  sessionId: number;
  onLockIn: () => void;
  onLeave: () => void;
};

export function DebriefStep({ sessionId, onLockIn, onLeave }: Props) {
  const navigate = useNavigate();
  const practise = usePractiseRule();
  return (
    <WrapUpScreen
      isStartingRun={practise.isStartingRun}
      onLeave={onLeave}
      onLockIn={onLockIn}
      onPractiseRule={practise.onPractiseRule}
      onRehearse={(id) => void navigate(rehearseLocation(id))}
      sessionId={sessionId}
    />
  );
}
