import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { Repeat } from 'lucide-react';
import { PracticeTile } from '@/shared/ui/practice-tile';
import { rehearsalOfferAtom } from '../../model/rehearse';

type Props = { onOpen: () => void };

export function RehearseCard({ onOpen }: Props) {
  const offer = Option.getOrNull(AsyncResult.value(useAtomValue(rehearsalOfferAtom)));
  if (offer === null || offer.cards.length === 0) return null;
  return (
    <PracticeTile
      description="Say your own better answers again with fewer cues."
      icon={<Repeat size={18} strokeWidth={1.8} />}
      onOpen={onOpen}
      title="Rehearse"
    />
  );
}
