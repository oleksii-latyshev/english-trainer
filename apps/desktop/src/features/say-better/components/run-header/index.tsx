import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { useContext } from 'react';
import { Button } from '@/shared/ui/button';
import { progressLabel } from '../../helpers/run-copy';
import { cursorAtom, runAtom } from '../../model/atoms';

export function RunHeader() {
  const registry = useContext(RegistryContext);
  const run = Option.getOrNull(AsyncResult.value(useAtomValue(runAtom)));
  const cursor = useAtomValue(cursorAtom);
  if (run === null) return null;
  const total = run.cards.length;
  const isSummary = cursor >= total;
  const reached = isSummary ? total : cursor + 1;
  return (
    <div className="flex h-10 items-center gap-4">
      <span
        aria-label={`Answer ${reached} of ${total}`}
        className="flex flex-none gap-1.5"
        role="img"
      >
        {run.cards.map((card, index) => (
          <span
            className={`h-1.5 w-10 rounded-full ${index < reached ? 'bg-accent' : 'bg-quiet-line'}`}
            key={`${card.session_id}:${card.sequence}`}
          />
        ))}
      </span>
      <span className="text-muted">{isSummary ? 'Summary' : progressLabel(cursor, total)}</span>
      {!isSummary && (
        <Button
          className="ml-auto"
          onClick={() => registry.set(cursorAtom, total)}
          size="sm"
          tone="secondary"
        >
          End review
        </Button>
      )}
    </div>
  );
}
