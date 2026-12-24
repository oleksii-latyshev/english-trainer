import { GlassPanel } from '@/shared/ui/glass-panel';
import type { ProgressSnapshot } from '../../types';
import { TrendBlock } from '../trend-block';

export function SpeakingCard({ progress }: { progress: ProgressSnapshot }) {
  const { speaking, week_starts: weekStarts } = progress;
  return (
    <GlassPanel aria-label="Speaking" className="flex flex-col gap-3 p-5">
      <h2 className="text-body font-bold">Speaking</h2>
      <TrendBlock
        name="Minutes spoken"
        series={speaking.minutes}
        unit="minutes"
        weekStarts={weekStarts}
      />
      <TrendBlock
        name="Average answer length"
        series={speaking.average_answer_words}
        unit="words per answer"
        weekStarts={weekStarts}
      />
    </GlassPanel>
  );
}
