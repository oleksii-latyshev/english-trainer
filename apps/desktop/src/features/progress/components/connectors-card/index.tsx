import { GlassPanel } from '@/shared/ui/glass-panel';
import { connectorStatus, connectorStreakLine } from '../../helpers/connector-status';
import type { ProgressSnapshot } from '../../types';
import { TrendBlock } from '../trend-block';

export function ConnectorsCard({ progress }: { progress: ProgressSnapshot }) {
  const { connectors, week_starts: weekStarts } = progress;
  if (connectors.length === 0) return null;
  return (
    <GlassPanel aria-label="Linking words you are adding" className="flex flex-col gap-3 p-5">
      <h2 className="text-body font-bold">Linking words you are adding</h2>
      {connectors.map((connector) => {
        const streak = connectorStreakLine(connector);
        return (
          <div className="flex flex-col gap-1" key={connector.word}>
            <TrendBlock
              name={connector.word}
              series={connector.per_100_words}
              status={connectorStatus(connector)}
              unit="per 100 words"
              weekStarts={weekStarts}
            />
            {streak && <span className="text-caption text-faint">{streak}</span>}
          </div>
        );
      })}
    </GlassPanel>
  );
}
