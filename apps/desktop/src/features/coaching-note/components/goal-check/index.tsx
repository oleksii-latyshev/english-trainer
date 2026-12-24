import { Chip } from '@/shared/ui/chip';
import { goalStatusView, offersPhrases } from '../../helpers/goal-status';
import type { RolePlayDebrief } from '../../types';

type Props = { debrief: RolePlayDebrief };

export function GoalCheck({ debrief }: Props) {
  const status = goalStatusView(debrief.status);
  return (
    <section
      aria-label="Role-play goal"
      className="border-line bg-surface flex flex-col gap-3 rounded-2xl border px-4.5 py-3.5"
    >
      <div className="flex items-start justify-between gap-3">
        <div className="flex min-w-0 flex-col gap-0.5">
          <h3 className="text-caption text-faint m-0 font-normal">Goal</h3>
          <p className="text-body m-0 font-semibold">{debrief.goal}</p>
        </div>
        <span role={debrief.status === 'checking' ? 'status' : undefined}>
          <Chip tone={status.tone}>{status.label}</Chip>
        </span>
      </div>
      <ul className="m-0 flex list-none flex-col gap-2 p-0">
        {debrief.points.map((point) => (
          <li className="flex flex-col gap-1" key={point.label}>
            <div className="text-body flex items-baseline gap-2">
              <span
                aria-hidden="true"
                className={point.is_met ? 'text-ok-text font-bold' : 'text-warn-text font-bold'}
              >
                {point.is_met ? '✓' : '·'}
              </span>
              <span>{point.label}</span>
            </div>
            {!point.is_met && offersPhrases(debrief.status, point.phrases) && (
              <div className="flex flex-col gap-1 pl-5">
                <span className="text-caption text-faint">Phrases that would have helped</span>
                <ul className="m-0 flex list-none flex-wrap gap-1.5 p-0">
                  {point.phrases.map((phrase) => (
                    <li key={phrase}>
                      <Chip>“{phrase}”</Chip>
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}
