import { Sparkline } from '@/shared/ui/sparkline';
import { formatRate, hasAnyWeek, latestValue, whichWeek } from '../../helpers/progress-copy';

type Props = {
  name: string;
  unit: string;
  series: readonly (number | null)[];
  weekStarts: readonly string[];
  status?: string;
};

export function TrendBlock({ name, unit, series, weekStarts, status }: Props) {
  const latest = latestValue(series);
  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex flex-wrap items-baseline gap-x-2">
        <h3 className="text-caption text-faint font-semibold">{name}</h3>
        {latest !== null && (
          <span className="text-caption text-faint ml-auto">
            {status ?? whichWeek(latest, weekStarts)}
          </span>
        )}
      </div>
      {latest === null ? (
        <span className="text-muted">No conversations in these weeks yet.</span>
      ) : (
        <div className="flex items-baseline gap-1.5">
          <span className="text-2xl font-bold tracking-tight">{formatRate(latest.value)}</span>
          <span className="text-muted">{unit}</span>
        </div>
      )}
      {hasAnyWeek(series) && <Sparkline label={`${name}, week by week`} values={series} />}
    </div>
  );
}
