import { Button } from '@/shared/ui/button';
import type { RehearsePass } from '../../helpers/rehearse-blanks';
import { PASS_NAMES, positionLine } from '../../helpers/rehearse-copy';

type Props = {
  position: number;
  total: number;
  pass: RehearsePass;
  isDone: boolean;
  onLeave: () => void;
};

export function RehearseHeader({ position, total, pass, isDone, onLeave }: Props) {
  const reached = isDone ? PASS_NAMES.length : pass;
  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
      <div className="flex min-w-0 flex-col gap-0.5">
        <h1 className="m-0 text-xl font-semibold">Rehearse</h1>
        <span className="text-caption text-muted">
          {isDone ? 'All answers' : positionLine(position, total, pass)}
        </span>
      </div>
      <ol
        aria-label={`Pass ${reached} of ${PASS_NAMES.length}`}
        className="m-0 ml-auto flex list-none gap-2 p-0"
      >
        {PASS_NAMES.map((name, index) => (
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
