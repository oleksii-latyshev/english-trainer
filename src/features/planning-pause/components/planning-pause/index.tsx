import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { useContext } from 'react';
import {
  endPlanningPause,
  planningPauseSecondsAtom,
  planningPauseStartAtom,
} from '@/core/practice-turn';
import { Button } from '@/shared/ui/button';
import { countdownLabel, FRAME_STEPS } from '../../helpers/pause-copy';

export function PlanningPause() {
  const registry = useContext(RegistryContext);
  const isOpen = useAtomValue(planningPauseStartAtom) !== null;
  const seconds = useAtomValue(planningPauseSecondsAtom);
  if (!isOpen) return null;
  return (
    <section
      aria-label="Plan your answer"
      className="border-line bg-surface mb-3 flex flex-col gap-3 rounded-2xl border px-4.5 py-4"
    >
      <div className="flex items-center gap-2">
        <h2 className="text-body font-bold">Plan your answer</h2>
        <span aria-live="polite" className="text-caption text-muted ml-auto font-semibold">
          {countdownLabel(seconds)}
        </span>
      </div>
      <ol className="m-0 grid list-none gap-2 p-0 sm:grid-cols-2">
        {FRAME_STEPS.map((step, index) => (
          <li className="bg-quiet flex items-baseline gap-2 rounded-xl px-3 py-2" key={step.label}>
            <span className="text-caption text-faint">{index + 1}</span>
            <span className="text-body">
              <span className="font-semibold">{step.label}</span>
              <span className="text-muted"> — {step.hint}</span>
            </span>
          </li>
        ))}
      </ol>
      <div>
        <Button onClick={() => endPlanningPause(registry)} size="sm" tone="primary">
          Speak now
        </Button>
      </div>
    </section>
  );
}
