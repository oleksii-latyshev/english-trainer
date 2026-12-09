import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { Sparkline } from '@/shared/ui/sparkline';
import { resultLine, streakLine, timesLine } from '../../helpers/connector-copy';
import { sinceLine, trendLine } from '../../helpers/crutch-copy';
import { connectorCardAtom } from '../../model/atoms';
import type { ConnectorCard } from '../../types';

function Trend({ card }: { card: ConnectorCard }) {
  const line = trendLine(card.trend);
  return (
    <div className="flex items-center gap-3">
      <Sparkline className="w-24 shrink-0" label="Uses per talk" values={card.trend} />
      <div className="flex flex-col">
        <span className="text-caption text-foreground font-semibold">{timesLine(card)}</span>
        {line && <span className="text-caption text-faint">{line}</span>}
      </div>
    </div>
  );
}

function Card({ card }: { card: ConnectorCard }) {
  const result = resultLine(card);
  return (
    <section
      aria-label="Linking word of the week"
      className="border-line flex flex-col gap-2.5 rounded-xl border px-3.5 py-3"
    >
      <div className="flex flex-wrap items-baseline gap-x-2">
        <h4 className="text-caption text-faint m-0 font-normal">Linking word of the week</h4>
        <span className="text-caption text-faint ml-auto">{sinceLine(card.since)}</span>
      </div>
      <span className="text-body text-foreground font-semibold">
        <mark className="bg-ok-bg text-ok rounded-sm px-0.5">{card.word}</mark>
      </span>
      {!card.is_done && <Trend card={card} />}
      {result && (
        <p className={`text-caption m-0 font-semibold ${card.is_done ? 'text-ok' : 'text-muted'}`}>
          {result}
        </p>
      )}
      {!card.is_done && (
        <>
          <p className="text-caption text-muted leading-copy m-0">{card.why}</p>
          <p className="text-caption text-foreground leading-copy m-0" data-word-lookup>
            <span className="text-faint">Try: </span>
            {card.example}
          </p>
          <p className="text-caption text-faint m-0">{streakLine(card)}</p>
        </>
      )}
    </section>
  );
}

export function ConnectorCardBlock({ sessionId }: { sessionId: number }) {
  const card = Option.getOrNull(AsyncResult.value(useAtomValue(connectorCardAtom(sessionId))));
  return card ? <Card card={card} /> : null;
}
