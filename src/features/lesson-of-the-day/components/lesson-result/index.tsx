import { Check, Minus } from 'lucide-react';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import {
  heardNote,
  NO_TOMORROW_LINE,
  paceComparison,
  phraseAgainNote,
  resultRows,
  stepsDoneLine,
  tomorrowLines,
} from '../../helpers/lesson-copy';
import type { LessonView } from '../../types';

type Props = {
  view: LessonView;
  onOpenDebrief: (sessionId: number) => void;
  onDone: () => void;
  listenNote?: string;
};

function SayAgainSection({ view }: { view: LessonView }) {
  const sayAgain = view.say_again;
  if (sayAgain === null) return null;
  return (
    <section aria-label="Before and after" className="flex w-full max-w-130 flex-col gap-2">
      <h3 className="m-0 text-left text-base font-semibold">Say it again · before and after</h3>
      <GlassPanel className="py-1">
        <p className="border-line-soft m-0 border-b px-4 py-2.5 text-left font-semibold">
          {paceComparison(view)}
        </p>
        <ul className="m-0 flex list-none flex-col p-0">
          {sayAgain.fixes.map((fix) => (
            <li
              className="border-line-soft flex items-center gap-3 border-b px-4 py-2.5 last:border-b-0"
              data-heard={fix.heard}
              key={fix.mistake_id}
            >
              <span className="flex flex-1 flex-col text-left">
                <span className="font-semibold">{fix.corrected}</span>
                <span className="text-muted text-sm">{fix.said}</span>
              </span>
              <span className="text-muted">{heardNote(fix.heard)}</span>
            </li>
          ))}
          {view.phrases.map((phrase) => (
            <li
              className="border-line-soft flex items-center gap-3 border-b px-4 py-2.5 last:border-b-0"
              data-phrase={phrase.phrase}
              key={phrase.phrase}
            >
              <span className="flex flex-1 flex-col text-left">
                <span className="font-semibold">{phrase.phrase}</span>
                {phrase.in_say_again === null ? null : (
                  <q className="text-muted text-sm" data-word-lookup>
                    {phrase.in_say_again}
                  </q>
                )}
              </span>
              <span className="text-muted">{phraseAgainNote(phrase)}</span>
            </li>
          ))}
        </ul>
      </GlassPanel>
    </section>
  );
}

function TomorrowSection({ view }: { view: LessonView }) {
  const lines = tomorrowLines(view);
  return (
    <section aria-label="Back tomorrow" className="flex w-full max-w-130 flex-col gap-2">
      <h3 className="m-0 text-left text-base font-semibold">Back tomorrow</h3>
      <GlassPanel className="py-1">
        {lines.length === 0 ? (
          <p className="text-muted m-0 px-4 py-2.5 text-left">{NO_TOMORROW_LINE}</p>
        ) : (
          <ul className="m-0 flex list-none flex-col p-0">
            {lines.map((line) => (
              <li
                className="border-line-soft flex items-center gap-3 border-b px-4 py-2.5 last:border-b-0"
                key={line.mistakeId}
              >
                <span className="flex-1 text-left font-semibold">{line.text}</span>
                {line.note === null ? null : <span className="text-muted">{line.note}</span>}
              </li>
            ))}
          </ul>
        )}
      </GlassPanel>
    </section>
  );
}

export function LessonResult({ view, onOpenDebrief, onDone, listenNote }: Props) {
  const sessionId = view.session_id;
  return (
    <section aria-label="Lesson result" className="flex flex-col items-center gap-4 text-center">
      <h2 className="m-0 text-2xl font-bold">Lesson done</h2>
      <p className="text-muted m-0">{stepsDoneLine(view)}</p>
      <SayAgainSection view={view} />
      <GlassPanel className="w-full max-w-130 py-1">
        <ul aria-label="Steps" className="m-0 flex list-none flex-col p-0">
          {resultRows(view, listenNote ?? null).map((row) => (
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
      <TomorrowSection view={view} />
      <Button onClick={onDone} tone="primary">
        Done
      </Button>
    </section>
  );
}
