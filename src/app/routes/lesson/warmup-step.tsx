import { useNavigate } from '@tanstack/react-router';
import { useEffect, useRef, useState } from 'react';
import { useReviewCommands, useWarmupHandoff } from '@/features/spoken-review';
import { SpokenReviewScreen } from '@/screens/spoken-review';

type Props = { onDone: () => void };

export function WarmupStep({ onDone }: Props) {
  const navigate = useNavigate();
  const review = useReviewCommands();
  const isHandedOff = useWarmupHandoff();
  const [isBegun, setIsBegun] = useState(false);
  const finish = useRef(onDone);
  finish.current = onDone;
  const begin = useRef(review.begin);
  begin.current = review.begin;

  useEffect(() => {
    begin.current('warmup');
    setIsBegun(true);
  }, []);

  useEffect(() => {
    if (isBegun && isHandedOff) finish.current();
  }, [isBegun, isHandedOff]);

  if (!isBegun) return null;
  return (
    <SpokenReviewScreen
      onBackToMemory={onDone}
      onOpenSettings={() => void navigate({ to: '/settings' })}
      onStartTalk={onDone}
    />
  );
}
