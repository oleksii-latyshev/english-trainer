import { useAtomMount, useAtomValue } from '@effect/atom-react';
import { Repeat } from 'lucide-react';
import { hasPhraseDrillAtom, phraseDrillUpdatesAtom } from '@/core/phrase-drill';
import { PracticeTile } from '@/shared/ui/practice-tile';

type Props = { onOpen: () => void };

export function DrillCard({ onOpen }: Props) {
  useAtomMount(phraseDrillUpdatesAtom);
  if (!useAtomValue(hasPhraseDrillAtom)) return null;
  return (
    <PracticeTile
      description="Learn a few phrases from your last talk, then use them in new sentences."
      icon={<Repeat size={18} strokeWidth={1.8} />}
      onOpen={onOpen}
      title="Rehearse"
    />
  );
}
