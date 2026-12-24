import { GlassPanel } from '@/shared/ui/glass-panel';
import { crutchCalmLine, crutchStatus } from '../../helpers/crutch-status';
import type { ProgressSnapshot } from '../../types';
import { TrendBlock } from '../trend-block';

export function CrutchesCard({ progress }: { progress: ProgressSnapshot }) {
  const { crutches, week_starts: weekStarts } = progress;
  if (crutches.length === 0) return null;
  return (
    <GlassPanel aria-label="Phrases you lean on" className="flex flex-col gap-3 p-5">
      <h2 className="text-body font-bold">Phrases you lean on</h2>
      {crutches.map((crutch) => {
        const calm = crutchCalmLine(crutch);
        return (
          <div className="flex flex-col gap-1" key={crutch.phrase}>
            <TrendBlock
              name={`“${crutch.phrase}”`}
              series={crutch.per_100_words}
              status={crutchStatus(crutch)}
              unit="per 100 words"
              weekStarts={weekStarts}
            />
            {calm && <span className="text-caption text-faint">{calm}</span>}
          </div>
        );
      })}
    </GlassPanel>
  );
}
