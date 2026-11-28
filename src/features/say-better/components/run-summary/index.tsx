import { useAtomValue } from '@effect/atom-react';
import type { SayBetterRun } from '@/core/say-better';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { cardKey, outcomeLabel, tallyLine } from '../../helpers/run-copy';
import { resultsAtom } from '../../model/atoms';

type Props = { run: SayBetterRun; onLeave: () => void };

export function RunSummary({ run, onLeave }: Props) {
  const results = useAtomValue(resultsAtom);
  const rows = run.cards.map((card) => ({
    card,
    result: results[cardKey({ sessionId: card.session_id, sequence: card.sequence })],
  }));
  const passed = rows.filter((row) => row.result?.passed).length;
  return (
    <GlassPanel
      aria-label="Review summary"
      className="flex flex-1 flex-col items-center justify-center gap-6 px-10 py-10 text-center"
    >
      <h2 className="m-0 text-2xl font-bold">Review done</h2>
      <p className="text-muted m-0">{tallyLine(passed, rows.length)}</p>
      <ul className="m-0 flex w-full max-w-2xl list-none flex-col gap-2 p-0">
        {rows.map(({ card, result }) => (
          <li
            className="border-line flex min-h-12 items-center gap-3 rounded-xl border px-4 py-2 text-left"
            key={`${card.session_id}:${card.sequence}`}
          >
            <span className="min-w-0 flex-1 truncate" data-word-lookup>
              {result?.comparison.target || card.said}
            </span>
            <Chip tone={result?.passed ? 'success' : 'neutral'}>{outcomeLabel(result)}</Chip>
          </li>
        ))}
      </ul>
      <Button onClick={onLeave} tone="primary">
        Back to Mistakes
      </Button>
    </GlassPanel>
  );
}
