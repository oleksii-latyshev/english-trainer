import { Check, Minus } from 'lucide-react';
import type { StripItem, StripState } from '../../helpers/lesson-steps';

type Props = { items: readonly StripItem[] };

const DOT: Readonly<Record<StripState, string>> = {
  done: 'bg-ok-soft text-ok',
  skipped: 'bg-surface-2 text-muted',
  current: 'bg-accent text-on-accent',
  pending: 'bg-surface-2 text-faint',
};

const STATE_WORD: Readonly<Record<StripState, string>> = {
  done: 'done',
  skipped: 'skipped',
  current: 'current step',
  pending: 'not started',
};

function Dot({ item }: { item: StripItem }) {
  if (item.state === 'done') return <Check aria-hidden="true" className="size-3.5" />;
  if (item.state === 'skipped') return <Minus aria-hidden="true" className="size-3.5" />;
  return <span aria-hidden="true">{item.number}</span>;
}

export function StepStrip({ items }: Props) {
  return (
    <ol
      aria-label="Lesson steps"
      className="max-narrow:gap-2 m-0 flex w-full list-none flex-wrap items-center justify-center gap-4 p-0"
    >
      {items.map((item) => (
        <li
          aria-current={item.state === 'current' ? 'step' : undefined}
          className={`text-caption flex items-center gap-1.5 ${item.state === 'current' ? 'text-foreground font-semibold' : 'text-muted'}`}
          key={item.step}
        >
          <span
            className={`flex size-5.5 items-center justify-center rounded-full text-xs font-bold ${DOT[item.state]}`}
          >
            <Dot item={item} />
          </span>
          <span>{item.label}</span>
          <span className="sr-only">{STATE_WORD[item.state]}</span>
        </li>
      ))}
    </ol>
  );
}
