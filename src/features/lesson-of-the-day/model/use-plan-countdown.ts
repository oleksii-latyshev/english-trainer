import { useEffect, useEffectEvent, useState } from 'react';
import { PLAN_SECONDS, secondsLeft } from '../helpers/plan-clock';

const TICK_MS = 250;

export function usePlanCountdown(isRunning: boolean, onDone: () => void): number {
  const [left, setLeft] = useState(PLAN_SECONDS);
  const finish = useEffectEvent(onDone);
  useEffect(() => {
    if (!isRunning) return;
    const startedAt = Date.now();
    const timer = setInterval(() => {
      const remaining = secondsLeft(startedAt, Date.now());
      setLeft(remaining);
      if (remaining > 0) return;
      clearInterval(timer);
      finish();
    }, TICK_MS);
    return () => clearInterval(timer);
  }, [isRunning]);
  return left;
}
