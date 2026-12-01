import { useNavigate } from '@tanstack/react-router';
import { WrapUpScreen } from '@/screens/wrap-up';
import { lockInLocation } from './lock-in-location';
import { usePractiseRule } from './use-practise-rule';

export function WrapUpRoute() {
  const navigate = useNavigate();
  const practise = usePractiseRule();
  return (
    <WrapUpScreen
      isStartingRun={practise.isStartingRun}
      onLeave={() => void navigate({ to: '/' })}
      onLockIn={(sessionId) => void navigate(lockInLocation(sessionId))}
      onPractiseRule={practise.onPractiseRule}
    />
  );
}
