import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { useContext, useRef } from 'react';
import { evaStageAtom } from '@/core/eva-growth';
import { Button } from '@/shared/ui/button';
import { Eva } from '@/shared/ui/eva';
import { foldedCopy } from '../../helpers/card-copy';
import { undoFold } from '../../model/card';
import type { CardState } from '../../types';
import { useFitCard } from './card-shell';

type Props = { card: Extract<CardState, { tag: 'folded' }> };

export function FoldedPill({ card }: Props) {
  const registry = useContext(RegistryContext);
  const stage = useAtomValue(evaStageAtom);
  const root = useRef<HTMLDivElement>(null);
  useFitCard(root);
  return (
    <div
      className="bg-surface text-foreground flex h-12 w-full items-center gap-3 rounded-full px-4"
      ref={root}
      role="status"
    >
      <Eva decorative mood="happy" size={16} stage={stage} />
      <p className="text-control m-0 flex-1 truncate">{foldedCopy(card.leave, card.until)}</p>
      <Button onClick={() => undoFold(registry)} size="sm" tone="quiet">
        Undo
      </Button>
    </div>
  );
}
