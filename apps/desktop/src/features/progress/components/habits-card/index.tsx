import { GlassPanel } from '@/shared/ui/glass-panel';
import type { ProgressSnapshot } from '../../types';
import { TrendBlock } from '../trend-block';

export function HabitsCard({ progress }: { progress: ProgressSnapshot }) {
  const { habits, week_starts: weekStarts } = progress;
  return (
    <GlassPanel aria-label="Everyday words" className="flex flex-col gap-3 p-5">
      <h2 className="text-body font-bold">Everyday words</h2>
      {habits.length === 0 ? (
        <span className="text-muted">
          No everyday word stands out yet. It needs a few longer conversations.
        </span>
      ) : (
        habits.map((habit) => (
          <TrendBlock
            key={habit.word}
            name={`“${habit.word}”`}
            series={habit.per_100_words}
            unit="per 100 words"
            weekStarts={weekStarts}
          />
        ))
      )}
    </GlassPanel>
  );
}
