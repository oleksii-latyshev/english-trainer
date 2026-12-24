import { useAtomSet, useAtomValue } from '@effect/atom-react';
import { ChevronUp } from 'lucide-react';
import { evaStageAtom } from '@/core/eva-growth';
import { evaFoldedAtom } from '@/core/eva-look';
import { Button } from '@/shared/ui/button';
import { Eva } from '@/shared/ui/eva';
import { evaMoodFor } from '../../helpers/turn-state';
import { useTurn } from '../../model/use-composer';
import { flowSignalsAtom } from '../../model/view-atoms';

const AVATAR_SIZE = 36;

export function FoldedEva() {
  const { state, presentation } = useTurn();
  const stage = useAtomValue(evaStageAtom);
  const flow = useAtomValue(flowSignalsAtom);
  const setFolded = useAtomSet(evaFoldedAtom);
  return (
    <button
      aria-label="Unfold Eva"
      className="focus-visible:outline-accent group inline-flex shrink-0 cursor-pointer items-center gap-2 rounded-full pr-2 focus-visible:outline-2"
      onClick={() => setFolded(false)}
      type="button"
    >
      <span className="inline-flex transition-transform group-hover:scale-110 motion-reduce:transition-none">
        <Eva
          label=""
          mood={evaMoodFor(state, flow, { isHelpOpen: false })}
          size={AVATAR_SIZE}
          stage={stage}
        />
      </span>
      <span className="text-caption font-semibold" role="status">
        <span className="sr-only">Eva, </span>
        {presentation.stateWord}
      </span>
    </button>
  );
}

export function FoldEvaButton({ className }: { className?: string }) {
  const setFolded = useAtomSet(evaFoldedAtom);
  return (
    <Button
      aria-label="Fold Eva"
      className={className}
      iconOnly
      onClick={() => setFolded(true)}
      size="sm"
      tone="quiet"
    >
      <ChevronUp aria-hidden="true" />
    </Button>
  );
}
