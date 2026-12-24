import type { RolePlayBrief as Brief } from '@/core/practice-session';
import { Chip } from '@/shared/ui/chip';
import { GlassPanel } from '@/shared/ui/glass-panel';

type Props = { brief: Brief };

export function RolePlayBrief({ brief }: Props) {
  return (
    <GlassPanel
      aria-label="Role-play brief"
      className="mx-auto grid w-full max-w-205 grid-cols-2 gap-6 px-5 py-4"
    >
      <div className="flex flex-col gap-1">
        <h2 className="text-caption text-muted font-semibold">Situation</h2>
        <p className="text-body">{brief.situation}</p>
      </div>
      <div className="flex flex-col gap-1.5">
        <h2 className="text-caption text-muted font-semibold">Your goal</h2>
        <p className="text-body font-semibold">{brief.goal}</p>
        <ul className="flex flex-wrap gap-1.5">
          {brief.points.map((point) => (
            <li key={point}>
              <Chip>{point}</Chip>
            </li>
          ))}
        </ul>
      </div>
    </GlassPanel>
  );
}
