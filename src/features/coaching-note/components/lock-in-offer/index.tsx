import { useAtom } from '@effect/atom-react';
import { useShownCalque } from '@/core/translation-settings';
import { Button } from '@/shared/ui/button';
import { CalqueNote } from '@/shared/ui/calque-note';
import { ContrastPair } from '@/shared/ui/contrast-pair';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { MarkedRewrite } from '@/shared/ui/marked-rewrite';
import { lockInButtonLabel, pathSteps } from '../../helpers/lock-in-path';
import { lockInDismissedAtom } from '../../model/atoms';
import type { DebriefWord, LockInOffer as Offer } from '../../types';
import { SummaryWords } from '../summary-words';

type SheetLine = Offer['sheets'][number]['lines'][number];

type Props = {
  offer: Offer;
  words: readonly DebriefWord[];
  taken: readonly DebriefWord[];
  onLockIn: (sessionId: number) => void;
  onRehearse: (sessionId: number) => void;
};

const DONE_LINE = 'Locked in. They come back tomorrow.';

const MARKER_TONES = {
  done: 'bg-ok-bg text-ok',
  current: 'bg-accent text-white',
  next: 'bg-quiet-line',
} as const;

function Path({ offer, phraseCount }: { offer: Offer; phraseCount: number }) {
  return (
    <ol aria-label="What comes next" className="m-0 flex list-none flex-wrap gap-x-5 gap-y-2 p-0">
      {pathSteps(offer, phraseCount).map((step) => (
        <li
          aria-current={step.state === 'current' ? 'step' : undefined}
          className={`text-caption flex items-center gap-2 ${step.state === 'current' ? 'text-foreground font-semibold' : 'text-faint'}`}
          key={step.number}
        >
          <span
            className={`flex size-5 items-center justify-center rounded-full text-xs ${MARKER_TONES[step.state]}`}
          >
            {step.state === 'done' ? '✓' : step.number}
          </span>
          {step.label}
        </li>
      ))}
    </ol>
  );
}

function Previews({ offer }: { offer: Offer }) {
  return (
    <ul className="m-0 flex list-none flex-col gap-2 p-0">
      {offer.mistakes.map((mistake) => (
        <li className="flex flex-col gap-0.5" key={mistake.mistake_id}>
          {mistake.rule_title && (
            <span className="text-caption text-faint">{mistake.rule_title}</span>
          )}
          <span className="flex flex-wrap items-baseline gap-x-2" data-word-lookup>
            <s className="text-caption text-muted">{mistake.said}</s>
            <span aria-hidden="true">→</span>
            <MarkedRewrite rewrite={mistake.corrected} transcript={mistake.said} />
          </span>
        </li>
      ))}
    </ul>
  );
}

function Card({ offer, onLockIn, onRehearse }: Pick<Props, 'offer' | 'onLockIn' | 'onRehearse'>) {
  const [isDismissed, setDismissed] = useAtom(lockInDismissedAtom(offer.session_id));
  if (offer.phase === 'done') {
    return (
      <div className="flex flex-col gap-3">
        <p className="text-body text-ok m-0 font-semibold" role="status">
          {DONE_LINE}
        </p>
        <div>
          <Button onClick={() => onRehearse(offer.session_id)} tone="primary">
            Rehearse phrases
          </Button>
        </div>
      </div>
    );
  }
  if (isDismissed) {
    return (
      <div className="flex flex-wrap items-center gap-3">
        <p className="text-caption text-muted m-0">The mistakes stay in your Mistakes queue.</p>
        <Button onClick={() => setDismissed(false)} size="sm" tone="quiet">
          Show Lock it in
        </Button>
      </div>
    );
  }
  return (
    <GlassPanel aria-label="Lock in today's mistakes" className="flex flex-col gap-3 px-5 py-4">
      <h4 className="text-body m-0 font-semibold">Lock in today’s mistakes</h4>
      <p className="text-caption text-muted leading-copy m-0">
        {offer.has_fix_round
          ? 'Five short rounds on each: fix it yourself, pick the right version, fill the gap, write it, say it.'
          : 'Four short rounds on each: pick the right version, fill the gap, write it, say it.'}
      </p>
      <Previews offer={offer} />
      <div className="flex flex-wrap items-center gap-3">
        <Button onClick={() => onLockIn(offer.session_id)} tone="primary">
          {lockInButtonLabel(offer)}
        </Button>
        <Button onClick={() => setDismissed(true)} tone="ghost">
          Not now
        </Button>
      </div>
    </GlassPanel>
  );
}

function CheatSheetLine({ line }: { line: SheetLine }) {
  const calque = useShownCalque(line.calque);
  return (
    <li className="flex flex-col gap-1">
      <span className="flex flex-wrap items-baseline gap-x-2">
        <MarkedRewrite rewrite={line.corrected} transcript={line.said} />
        <span className="text-caption text-faint">— not “{line.said}”</span>
      </span>
      <p className="text-caption text-muted leading-copy m-0" data-word-lookup>
        {line.explanation}
      </p>
      {calque && <CalqueNote {...calque} />}
      <ContrastPair lines={line.contrast} />
    </li>
  );
}

function CheatSheet({ offer }: { offer: Offer }) {
  if (offer.sheets.length === 0) return null;
  return (
    <div className="flex flex-col gap-3">
      {offer.sheets.map((sheet) => (
        <div className="flex flex-col gap-1" key={sheet.rule_key}>
          <span className="text-body text-foreground font-semibold">{sheet.title}</span>
          <p className="text-caption text-muted leading-copy m-0">{sheet.summary}</p>
          <ul className="m-0 flex list-none flex-col gap-1 p-0">
            {sheet.lines.map((line) => (
              <CheatSheetLine key={line.corrected} line={line} />
            ))}
          </ul>
        </div>
      ))}
    </div>
  );
}

export function LockInOffer({ offer, words, taken, onLockIn, onRehearse }: Props) {
  return (
    <div className="flex flex-col gap-4">
      <h3 className="m-0 text-xl font-semibold">Now make it stick.</h3>
      <Path offer={offer} phraseCount={words.length} />
      <div className="grid gap-5 lg:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)]">
        <Card offer={offer} onLockIn={onLockIn} onRehearse={onRehearse} />
        <aside aria-label="Look at these first" className="flex flex-col gap-4">
          {offer.phase !== 'done' && (
            <>
              <p className="text-caption text-muted m-0 font-semibold">
                Look at these first. They make the rounds easy.
              </p>
              <CheatSheet offer={offer} />
            </>
          )}
          <SummaryWords isRich taken={taken} title="Words to remember" words={words} />
        </aside>
      </div>
    </div>
  );
}
