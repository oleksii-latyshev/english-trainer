import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { rehearsalOfferAtom } from '../../model/rehearse';

type Props = { onOpen: () => void };

export function RehearseCard({ onOpen }: Props) {
  const offer = Option.getOrNull(AsyncResult.value(useAtomValue(rehearsalOfferAtom)));
  if (offer === null || offer.cards.length === 0) return null;
  return (
    <GlassPanel aria-label="Rehearse" className="flex flex-col gap-3 p-5">
      <h2 className="text-caption text-faint font-semibold">Rehearse</h2>
      <p className="text-control text-muted m-0">
        Say your own better answers again with fewer and fewer cues, until you can say them from
        memory.
      </p>
      <Button className="w-full" onClick={onOpen} tone="secondary">
        Rehearse answers
      </Button>
    </GlassPanel>
  );
}
