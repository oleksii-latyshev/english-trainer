import type { LockInView } from '@/core/mistakes';
import { Button } from '@/shared/ui/button';
import { allRoundsLine, roundLine, roundNames, roundNumber } from '../../helpers/lock-in-copy';

type Props = { view: LockInView; isDone: boolean; onLeave: () => void };

export function LockInHeader({ view, isDone, onLeave }: Props) {
  const names = roundNames(view.has_fix_round);
  const reached = isDone ? names.length : roundNumber(view);
  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
      <div className="flex min-w-0 flex-col gap-0.5">
        <h1 className="m-0 text-xl font-semibold">Lock it in</h1>
        <span className="text-caption text-muted">
          {isDone ? allRoundsLine(view.has_fix_round) : roundLine(view)}
        </span>
      </div>
      <ol
        aria-label={`Round ${reached} of ${names.length}`}
        className="m-0 ml-auto flex list-none gap-2 p-0"
      >
        {names.map((name, index) => (
          <li className="flex flex-col gap-1" key={name}>
            <span
              className={`h-1.5 w-14 rounded-full ${index < reached ? 'bg-accent' : 'bg-quiet-line'}`}
            />
            <span
              className={`text-xs ${index + 1 === reached && !isDone ? 'text-foreground font-semibold' : 'text-faint'}`}
            >
              {name}
            </span>
          </li>
        ))}
      </ol>
      {!isDone && (
        <Button onClick={onLeave} size="sm" tone="secondary">
          Finish later
        </Button>
      )}
    </div>
  );
}
