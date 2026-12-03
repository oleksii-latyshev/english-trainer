import { Check } from 'lucide-react';
import type { DrillStep, PhraseDrillAnswered, PhraseDrillItem } from '@/core/phrase-drill';
import { Button } from '@/shared/ui/button';
import { MarkedTyped } from '@/shared/ui/marked-typed';
import { nextLabel, RETRY_QUEUED_NOTE, verdict } from '../../helpers/drill-copy';

type Props = {
  step: DrillStep;
  item: PhraseDrillItem;
  answered: PhraseDrillAnswered;
  onNext: () => void;
};

function Words({ answered }: { answered: PhraseDrillAnswered }) {
  return (
    <ul aria-label="Words of the phrase" className="m-0 flex list-none flex-wrap gap-2 p-0">
      {answered.words.map((word, index) => (
        <li
          className={`text-caption inline-flex items-center gap-1.5 rounded-full border px-3 py-1 font-semibold ${word.said ? 'border-ok-line bg-ok-soft text-ok-text' : 'border-warn-line bg-warn-soft text-warn-text'}`}
          // biome-ignore lint/suspicious/noArrayIndexKey: The words are positional output of one phrase.
          key={index}
        >
          {word.said ? (
            <Check aria-hidden="true" className="size-3.5" />
          ) : (
            <span aria-hidden="true">·</span>
          )}
          {word.text}
          <span className="sr-only">{word.said ? ' said' : ' not said'}</span>
        </li>
      ))}
    </ul>
  );
}

export function DrillResult({ step, item, answered, onNext }: Props) {
  const missing =
    step === 'fill'
      ? answered.diff.filter((word) => word.mark === 'missing').map((word) => word.text)
      : answered.words.filter((word) => !word.said).map((word) => word.text);
  const tone = answered.passed ? 'border-ok-line bg-ok-bg' : 'border-warn-line bg-warn-soft';
  return (
    <>
      <div
        className={`rounded-control flex w-full flex-col gap-3 border px-5 py-4 text-left ${tone}`}
        role="status"
      >
        <b className={answered.passed ? 'text-ok' : 'text-warn-text'}>
          {verdict(step, answered.passed, missing)}
        </b>
        {step === 'fill' && (
          <div className="flex flex-col gap-1">
            <span className="text-caption text-muted font-semibold">You wrote</span>
            <MarkedTyped words={answered.diff} />
          </div>
        )}
        {step === 'say' && (
          <>
            <Words answered={answered} />
            {answered.heard && (
              <span className="text-caption text-muted" data-word-lookup>
                You said: “{answered.heard}”
              </span>
            )}
          </>
        )}
        {step === 'fill' ? (
          <p className="m-0 whitespace-pre-wrap" data-word-lookup>
            <span className="text-muted">The sentence: </span>
            {item.gap_before}
            <b>{answered.expected}</b>
            {item.gap_after}
          </p>
        ) : (
          <p className="m-0" data-word-lookup>
            <span className="text-muted">The phrase: </span>
            <b>{item.phrase}</b>
          </p>
        )}
        {answered.comes_back && (
          <span className="text-caption text-muted">{RETRY_QUEUED_NOTE}</span>
        )}
      </div>
      <div className="flex justify-end">
        <Button onClick={onNext} tone="primary">
          {nextLabel(answered.next === null)}
        </Button>
      </div>
    </>
  );
}
