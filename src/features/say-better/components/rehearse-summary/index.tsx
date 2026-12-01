import { useAtomValue } from '@effect/atom-react';
import type { RehearsalRun } from '@/core/say-better';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { MarkedRewrite } from '@/shared/ui/marked-rewrite';
import { cardKey, isFromMemory, outcomeLabel } from '../../helpers/rehearse-copy';
import { rehearseStateAtom } from '../../model/rehearse';

type Props = { run: RehearsalRun; onLeave: () => void };

export function RehearseSummary({ run, onLeave }: Props) {
  const { outcomes } = useAtomValue(rehearseStateAtom);
  return (
    <GlassPanel
      aria-label="Rehearse summary"
      className="flex flex-1 flex-col items-center justify-center gap-6 px-10 py-10 text-center"
    >
      <h2 className="m-0 text-2xl font-bold">You can say them now.</h2>
      <ul className="m-0 flex w-full max-w-2xl list-none flex-col gap-2 p-0">
        {run.cards.map((card) => {
          const outcome =
            outcomes[cardKey({ sessionId: card.session_id, sequence: card.sequence })];
          return (
            <li
              className="border-line flex flex-col gap-2 rounded-xl border px-4 py-3 text-left"
              key={`${card.session_id}:${card.sequence}`}
            >
              <span className="text-caption text-faint" data-word-lookup>
                {card.question}
              </span>
              <MarkedRewrite rewrite={card.better} transcript={card.said} />
              <Chip tone={outcome && isFromMemory(outcome) ? 'success' : 'neutral'}>
                {outcomeLabel(outcome)}
              </Chip>
            </li>
          );
        })}
      </ul>
      <Button onClick={onLeave} tone="primary">
        Done
      </Button>
    </GlassPanel>
  );
}
