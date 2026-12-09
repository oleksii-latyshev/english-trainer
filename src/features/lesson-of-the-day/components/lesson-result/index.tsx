import { Check, Minus } from 'lucide-react';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { resultRows, stepsDoneLine } from '../../helpers/lesson-copy';
import type { LessonView } from '../../types';

type Props = {
  view: LessonView;
  onOpenDebrief: (sessionId: number) => void;
  onDone: () => void;
};

export function LessonResult({ view, onOpenDebrief, onDone }: Props) {
  const sessionId = view.session_id;
  return (
    <section aria-label="Lesson result" className="flex flex-col items-center gap-4 text-center">
      <h2 className="m-0 text-2xl font-bold">Lesson done</h2>
      <p className="text-muted m-0">{stepsDoneLine(view)}</p>
      <GlassPanel className="w-full max-w-130 py-1">
        <ul className="m-0 flex list-none flex-col p-0">
          {resultRows(view).map((row) => (
            <li
              className="border-line-soft flex items-center gap-3 border-b px-4 py-2.5 last:border-b-0"
              data-state={row.state}
              key={row.step}
            >
              <span
                aria-hidden="true"
                className={`flex size-5.5 items-center justify-center rounded-full ${row.state === 'done' ? 'bg-ok-soft text-ok' : 'bg-surface-2 text-muted'}`}
              >
                {row.state === 'done' ? (
                  <Check className="size-3.5" />
                ) : (
                  <Minus className="size-3.5" />
                )}
              </span>
              <span className="flex-1 text-left font-semibold">{row.label}</span>
              {row.step === 'talk' && row.state === 'done' && sessionId !== null ? (
                <Button onClick={() => onOpenDebrief(sessionId)} size="sm" tone="ghost">
                  Open its Debrief
                </Button>
              ) : (
                <span className="text-muted">{row.note}</span>
              )}
            </li>
          ))}
        </ul>
      </GlassPanel>
      <Button onClick={onDone} tone="primary">
        Done
      </Button>
    </section>
  );
}
