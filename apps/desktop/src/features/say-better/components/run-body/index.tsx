import { useAtomMount, useAtomRefresh, useAtomValue } from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { Button } from '@/shared/ui/button';
import { Notice } from '@/shared/ui/notice';
import { cursorAtom, runAtom } from '../../model/atoms';
import { spokenEffectsAtom, spokenGuardAtom } from '../../model/spoken';
import { CardStage } from '../card-stage';
import { RunSummary } from '../run-summary';

type Props = {
  micBlockedReason: string | null;
  onLeave: () => void;
};

export function RunBody({ micBlockedReason, onLeave }: Props) {
  useAtomMount(spokenEffectsAtom);
  useAtomMount(spokenGuardAtom);
  const result = useAtomValue(runAtom);
  const cursor = useAtomValue(cursorAtom);
  const reload = useAtomRefresh(runAtom);
  return AsyncResult.match(result, {
    onInitial: () => (
      <Notice role="status" tone="quiet">
        Opening your earlier answers…
      </Notice>
    ),
    onFailure: () => (
      <Notice className="rounded-control flex items-center gap-3 border" role="alert" tone="quiet">
        <span className="flex-1">No earlier answers are waiting right now.</span>
        <Button onClick={reload} size="sm" tone="secondary">
          Try again
        </Button>
        <Button onClick={onLeave} size="sm" tone="quiet">
          Back to Mistakes
        </Button>
      </Notice>
    ),
    onSuccess: ({ value }) => {
      const card = value.cards[cursor];
      if (card === undefined) return <RunSummary onLeave={onLeave} run={value} />;
      return (
        <CardStage
          card={card}
          isLast={cursor >= value.cards.length - 1}
          key={`${card.session_id}:${card.sequence}`}
          micBlockedReason={micBlockedReason}
          position={cursor}
        />
      );
    },
  });
}
