import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { useShownCalque } from '@/core/translation-settings';
import { CalqueNote } from '@/shared/ui/calque-note';
import { Chip } from '@/shared/ui/chip';
import { Sparkline } from '@/shared/ui/sparkline';
import { calmLine, sinceLine, trendLine, usesLine } from '../../helpers/crutch-copy';
import { crutchCardAtom } from '../../model/atoms';
import type { CrutchCard } from '../../types';

type Example = NonNullable<CrutchCard['example']>;

const SAID_MARK = 'bg-warn-soft text-warn-text rounded-sm px-0.5';
const BETTER_MARK = 'bg-ok-bg text-ok rounded-sm px-0.5';

function Sentence({ example, isBetter }: { example: Example; isBetter: boolean }) {
  return (
    <p className="text-body text-foreground leading-copy m-0" data-word-lookup>
      {example.before}
      <mark className={isBetter ? BETTER_MARK : SAID_MARK}>
        {isBetter ? example.replacement : example.said_phrase}
      </mark>
      {example.after}
    </p>
  );
}

function OwnAnswer({ example }: { example: Example }) {
  return (
    <div className="bg-quiet flex flex-col gap-1.5 rounded-xl px-3 py-2.5">
      <h5 className="text-caption text-faint m-0 font-normal">In your answer</h5>
      <Sentence example={example} isBetter={false} />
      <Sentence example={example} isBetter />
    </div>
  );
}

function Trend({ card }: { card: CrutchCard }) {
  const line = trendLine(card.trend);
  return (
    <div className="flex items-center gap-3">
      <Sparkline className="w-24 shrink-0" label="Uses per talk" values={card.trend} />
      <div className="flex flex-col">
        <span className="text-caption text-foreground font-semibold">
          {usesLine(card.in_session)}
        </span>
        {line && <span className="text-caption text-faint">{line}</span>}
      </div>
    </div>
  );
}

function Card({ card }: { card: CrutchCard }) {
  const calm = calmLine(card);
  const calque = useShownCalque(card.calque);
  return (
    <section
      aria-label="Phrase of the week"
      className="border-line flex flex-col gap-2.5 rounded-xl border px-3.5 py-3"
    >
      <div className="flex flex-wrap items-baseline gap-x-2">
        <h4 className="text-caption text-faint m-0 font-normal">Phrase of the week</h4>
        <span className="text-caption text-faint ml-auto">{sinceLine(card.since)}</span>
      </div>
      <span className="text-body text-foreground font-semibold">
        <mark className={SAID_MARK}>“{card.phrase}”</mark>
      </span>
      {!card.is_done && <Trend card={card} />}
      {calm && (
        <p className={`text-caption m-0 font-semibold ${card.is_done ? 'text-ok' : 'text-muted'}`}>
          {calm}
        </p>
      )}
      {!card.is_done && (
        <>
          <p className="text-caption text-muted leading-copy m-0">{card.why}</p>
          {calque && <CalqueNote {...calque} />}
          <div className="flex flex-wrap items-center gap-1.5">
            <span className="text-caption text-faint">Say instead</span>
            {card.replacements.map((replacement) => (
              <Chip key={replacement} tone="success">
                {replacement}
              </Chip>
            ))}
          </div>
          {card.example && <OwnAnswer example={card.example} />}
          <p className="text-caption text-faint m-0">
            Lock it in drills it next. Eva may ask one question where you would reach for it.
          </p>
        </>
      )}
    </section>
  );
}

export function CrutchCardBlock({ sessionId }: { sessionId: number }) {
  const card = Option.getOrNull(AsyncResult.value(useAtomValue(crutchCardAtom(sessionId))));
  return card ? <Card card={card} /> : null;
}
