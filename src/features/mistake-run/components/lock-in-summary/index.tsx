import type { LockInSummaryItem } from '@/core/mistakes';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { MarkedRewrite } from '@/shared/ui/marked-rewrite';
import { roundNames, stepLine } from '../../helpers/lock-in-copy';

type Props = {
  items: readonly LockInSummaryItem[];
  onLeave: () => void;
  onRehearse: () => void;
};

function Dots({
  firstTry,
  selfFixed,
}: {
  firstTry: readonly boolean[];
  selfFixed: boolean | null;
}) {
  const results = selfFixed === null ? firstTry : [selfFixed, ...firstTry];
  return (
    <ul className="m-0 flex list-none gap-1.5 p-0">
      {roundNames(selfFixed !== null).map((name, index) => (
        <li
          aria-label={`${name}: ${results[index] ? 'right on the first try' : 'needed another try'}`}
          className={`size-2.5 rounded-full ${results[index] ? 'bg-ok' : 'bg-quiet-line'}`}
          key={name}
          role="img"
        />
      ))}
    </ul>
  );
}

export function LockInSummary({ items, onLeave, onRehearse }: Props) {
  return (
    <GlassPanel
      aria-label="Lock it in summary"
      className="flex flex-1 flex-col items-center justify-center gap-6 px-10 py-10 text-center"
    >
      <h2 className="m-0 text-2xl font-bold">Locked in. They come back tomorrow.</h2>
      <ul className="m-0 flex w-full max-w-2xl list-none flex-col gap-2 p-0">
        {items.map((item) => (
          <li
            className="border-line flex flex-col gap-1.5 rounded-xl border px-4 py-3 text-left"
            key={item.mistake_id}
          >
            <div className="flex flex-wrap items-baseline gap-x-2" data-word-lookup>
              <s className="text-muted">{item.said}</s>
              <span aria-hidden="true">→</span>
              <MarkedRewrite rewrite={item.corrected} transcript={item.said} />
            </div>
            <div className="flex flex-wrap items-center gap-3">
              <Dots firstTry={item.first_try} selfFixed={item.self_fixed} />
              <span className="text-caption text-muted">{stepLine(item.step)}</span>
            </div>
          </li>
        ))}
      </ul>
      <div className="flex flex-wrap justify-center gap-2">
        <Button onClick={onRehearse} tone="primary">
          Rehearse phrases
        </Button>
        <Button onClick={onLeave} tone="secondary">
          Done
        </Button>
      </div>
    </GlassPanel>
  );
}
