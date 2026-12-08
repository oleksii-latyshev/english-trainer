import { Button } from '@/shared/ui/button';
import { STEP_NAMES } from '../../helpers/drill-copy';

type Props = {
  line: string;
  reached: number;
  isRetry: boolean;
  onLeave: () => void;
};

function segment(index: number, reached: number, isFilled: boolean): string {
  if (isFilled || index < reached) return 'bg-accent';
  if (index === reached) return 'bg-linear-to-r from-accent from-50% to-quiet-line to-50%';
  return 'bg-quiet-line';
}

export function DrillHeader({ line, reached, isRetry, onLeave }: Props) {
  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
      <div className="flex min-w-0 flex-col gap-0.5">
        <h1 className="m-0 text-xl font-semibold">Rehearse</h1>
        <span className="text-caption text-muted">{line}</span>
      </div>
      <ol aria-label={line} className="m-0 ml-auto flex list-none gap-2 p-0">
        {STEP_NAMES.map((name, index) => (
          <li className="flex flex-col gap-1" key={name}>
            <span className={`h-1.5 w-20 rounded-full ${segment(index, reached, isRetry)}`} />
            <span
              className={`text-xs ${index === reached && !isRetry ? 'text-foreground font-semibold' : 'text-faint'}`}
            >
              {name}
            </span>
          </li>
        ))}
      </ol>
      <Button onClick={onLeave} size="sm" tone="secondary">
        Finish later
      </Button>
    </div>
  );
}
