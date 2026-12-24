import { Button } from '@/shared/ui/button';
import { STEPS } from '../../helpers/run-copy';

type Props = {
  line: string;
  step: number;
  hasKind: boolean;
  isDone: boolean;
  onBack: () => void;
  title: string;
};

export function RunHeader({ line, step, hasKind, isDone, onBack, title }: Props) {
  return (
    <div className="flex w-full flex-wrap items-center gap-x-4 gap-y-2">
      <div className="flex min-w-0 flex-col gap-0.5">
        <h1 className="m-0 text-xl font-semibold">{title}</h1>
        <span className="text-caption text-muted">{line}</span>
      </div>
      {hasKind && (
        <ol
          aria-label={`Step ${step + 1} of ${STEPS.length}`}
          className="m-0 ml-auto grid w-full max-w-xs list-none grid-cols-3 gap-2 p-0"
        >
          {STEPS.map((name, index) => (
            <li className="flex flex-col gap-1" key={name}>
              <span
                className={`h-1.5 rounded-full ${index <= step ? 'bg-accent' : 'bg-quiet-line'}`}
              />
              <span
                className={`text-xs ${index === step && !isDone ? 'text-foreground font-semibold' : 'text-faint'}`}
              >
                {name}
              </span>
            </li>
          ))}
        </ol>
      )}
      {!isDone && (
        <Button
          className={hasKind ? undefined : 'ml-auto'}
          onClick={onBack}
          size="sm"
          tone="secondary"
        >
          {hasKind ? 'Finish later' : 'Back to Start'}
        </Button>
      )}
    </div>
  );
}
