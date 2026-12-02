import { HeatCell } from '@/shared/ui/heat-cell';
import type { RecentDay } from '../../helpers/activity-grid';

export function RecentDaysGrid({ days }: { days: readonly RecentDay[] }) {
  return (
    <div aria-hidden="true" className="grid grid-cols-10 gap-0.5">
      {days.map((day) => (
        <HeatCell
          className="aspect-square size-auto w-full rounded-sm"
          key={day.date}
          level={day.level}
        />
      ))}
    </div>
  );
}
