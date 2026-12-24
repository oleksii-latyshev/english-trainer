import { RegistryContext, useAtom } from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { useContext } from 'react';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { reviewLastRoundAtom } from '../../model/atoms';
import { leaveDrill } from '../../model/drill';
import type { RetellOutcomeView } from '../../types';

type Props = {
  outcome: RetellOutcomeView;
  isLesson: boolean;
  onOpenDebrief: (sessionId: number) => void;
  onLeave: () => void;
};

type MetricView = RetellOutcomeView['result']['metrics'][number];

function Metric({ metric }: { metric: MetricView }) {
  return (
    <li className="border-line flex flex-col gap-1 rounded-xl border px-4 py-3 text-left">
      <span className="text-caption text-faint font-semibold">{metric.label}</span>
      <span className="text-lg font-bold tabular-nums">{metric.values.join(' → ')}</span>
      <span className="text-muted">{metric.reading}</span>
    </li>
  );
}

function headingOf(outcome: RetellOutcomeView): string {
  return outcome.result.metrics[0]?.values.length === 1 ? 'Told it again' : 'Three tellings done';
}

export function RetellResult({ outcome, isLesson, onOpenDebrief, onLeave }: Props) {
  const registry = useContext(RegistryContext);
  const [reviewing, review] = useAtom(reviewLastRoundAtom);
  return (
    <GlassPanel
      aria-label="Retelling result"
      className="flex flex-col items-center gap-5 px-8 py-8 text-center"
    >
      <h2 className="m-0 text-2xl font-bold">{headingOf(outcome)}</h2>
      <ul className="max-narrow:grid-cols-1 m-0 grid w-full max-w-3xl list-none grid-cols-2 gap-3 p-0">
        {outcome.result.metrics.map((metric) => (
          <Metric key={metric.kind} metric={metric} />
        ))}
      </ul>
      <div className="flex flex-wrap items-center justify-center gap-2">
        {!isLesson && (
          <Button
            onClick={() =>
              review({
                sessionId: outcome.session_id,
                onStarted: () => {
                  leaveDrill(registry);
                  onOpenDebrief(outcome.session_id);
                },
              })
            }
            pending={AsyncResult.isWaiting(reviewing)}
            tone="secondary"
          >
            Review round 3
          </Button>
        )}
        <Button onClick={onLeave} tone="primary">
          {isLesson ? 'Next' : 'Done'}
        </Button>
      </div>
    </GlassPanel>
  );
}
