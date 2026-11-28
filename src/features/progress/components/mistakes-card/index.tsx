import { GlassPanel } from '@/shared/ui/glass-panel';
import type { ProgressSnapshot } from '../../types';
import { RuleChange } from '../rule-change';
import { TrendBlock } from '../trend-block';

export function MistakesCard({ progress }: { progress: ProgressSnapshot }) {
  const { mistakes, week_starts: weekStarts } = progress;
  return (
    <GlassPanel aria-label="Mistakes" className="flex flex-col gap-3 p-5">
      <h2 className="text-body font-bold">Mistakes</h2>
      <TrendBlock
        name="Mistakes per 100 words"
        series={mistakes.per_100_words}
        unit="per 100 words"
        weekStarts={weekStarts}
      />
      {mistakes.improved !== null && (
        <RuleChange
          change={mistakes.improved}
          heading="Easier lately"
          weeksShown={weekStarts.length}
        />
      )}
      {mistakes.recurring !== null && (
        <RuleChange
          change={mistakes.recurring}
          heading="Still comes back"
          weeksShown={weekStarts.length}
        />
      )}
    </GlassPanel>
  );
}
