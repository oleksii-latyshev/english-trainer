import type { PhraseDrillItem } from '@/core/phrase-drill';
import { Button } from '@/shared/ui/button';
import { HearButton } from '../hear-button';

type Props = { item: PhraseDrillItem; onContinue: () => void };

function Fact({ title, text }: { title: string; text: string }) {
  return (
    <div className="flex min-w-0 flex-col gap-1">
      <span className="text-caption text-muted font-semibold">{title}</span>
      <p className="text-body leading-copy m-0" data-word-lookup>
        {text}
      </p>
    </div>
  );
}

export function LearnStep({ item, onContinue }: Props) {
  return (
    <>
      <div className="flex flex-wrap items-center gap-3">
        <h2 className="text-ok m-0 text-3xl font-bold">{item.phrase}</h2>
        <HearButton label="Hear it" showLabel text={item.phrase} />
      </div>
      {item.said && (
        <p className="text-muted m-0" data-word-lookup>
          In your answer you said “<s className="text-warn-text">{item.said}</s>”.
        </p>
      )}
      <div className="grid gap-4 sm:grid-cols-3">
        <Fact text={item.meaning} title="What it means" />
        <Fact text={item.when} title="Use it when" />
        <Fact text={item.not_when} title="Not when" />
      </div>
      <span className="text-caption text-muted font-semibold">In other sentences</span>
      <ul className="m-0 flex list-none flex-col gap-2 p-0">
        {item.examples.map((example) => (
          <li
            className="border-line bg-surface-2 flex items-center gap-3 rounded-xl border px-4 py-2.5"
            key={`${example.before}${example.phrase}${example.after}`}
          >
            <span className="leading-copy flex-1" data-word-lookup>
              {example.before}
              <mark className="bg-ok-bg text-ok rounded-sm px-1">{example.phrase}</mark>
              {example.after}
            </span>
            <HearButton
              label="Hear this sentence"
              text={`${example.before}${example.phrase}${example.after}`}
            />
          </li>
        ))}
      </ul>
      <div className="mt-auto flex justify-end">
        <Button onClick={onContinue} tone="primary">
          Got it
        </Button>
      </div>
    </>
  );
}
