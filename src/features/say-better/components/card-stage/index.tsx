import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { useContext } from 'react';
import type { SayBetterCard } from '@/core/say-better';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { cardKey } from '../../helpers/run-copy';
import { cursorAtom, resultsAtom } from '../../model/atoms';
import { Reveal } from '../reveal';
import { SpokenCapture } from '../spoken-capture';

type Props = {
  card: SayBetterCard;
  position: number;
  isLast: boolean;
  micBlockedReason: string | null;
};

export function CardStage({ card, position, isLast, micBlockedReason }: Props) {
  const registry = useContext(RegistryContext);
  const result =
    useAtomValue(resultsAtom)[cardKey({ sessionId: card.session_id, sequence: card.sequence })];
  function next() {
    registry.set(cursorAtom, position + 1);
  }
  return (
    <GlassPanel
      aria-label="Say it better"
      className="flex flex-1 flex-col items-center justify-center gap-6 px-10 py-10 text-center"
    >
      <div className="text-faint text-xs tracking-wide uppercase">Say it better</div>
      <p className="text-muted m-0" data-word-lookup>
        Eva asked: {card.question}
      </p>
      <p className="text-foreground m-0 max-w-2xl" data-word-lookup>
        You said: {card.said}
      </p>
      {result ? (
        <>
          <Reveal result={result} />
          <Button onClick={next} tone="primary">
            {isLast ? 'Finish' : 'Next →'}
          </Button>
        </>
      ) : (
        <>
          <p className="text-faint m-0 text-xs">Say your answer again, a bit better.</p>
          <SpokenCapture
            blockedReason={micBlockedReason}
            onSkip={next}
            question={card.question}
            sequence={card.sequence}
            sessionId={card.session_id}
          />
        </>
      )}
    </GlassPanel>
  );
}
