import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { Volume2 } from 'lucide-react';
import { useContext, useEffect } from 'react';
import { evaStageAtom } from '@/core/eva-growth';
import type { RehearsalCard } from '@/core/say-better';
import { createPlayback } from '@/core/speech';
import { Button } from '@/shared/ui/button';
import { Eva } from '@/shared/ui/eva';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { MarkedRewrite } from '@/shared/ui/marked-rewrite';
import type { RehearsePass } from '../../helpers/rehearse-blanks';
import { nextLabel, PEEKED_NOTE, passInstruction, passName } from '../../helpers/rehearse-copy';
import { advance, again, peek, rehearseStateAtom } from '../../model/rehearse';
import { RehearseCapture } from '../rehearse-capture';
import { RehearseNote } from '../rehearse-note';
import { RehearseText } from '../rehearse-text';

type Props = {
  card: RehearsalCard;
  pass: RehearsePass;
  isLast: boolean;
  micBlockedReason: string | null;
};

export function RehearseStage({ card, pass, isLast, micBlockedReason }: Props) {
  const registry = useContext(RegistryContext);
  const stage = useAtomValue(evaStageAtom);
  const { result, isPeeking } = useAtomValue(rehearseStateAtom);
  useEffect(() => {
    const playback = createPlayback(registry);
    playback.play(card.question);
    return () => playback.stop();
  }, [registry, card.question]);
  return (
    <div className="flex flex-1 flex-col items-center gap-5">
      <Eva decorative mood="curious" size={120} stage={stage} />
      <GlassPanel
        aria-label="Eva's question"
        className="flex flex-col items-center gap-2 px-6 py-4 text-center"
      >
        <p className="text-body m-0" data-word-lookup>
          {card.question}
        </p>
        <Button onClick={() => createPlayback(registry).play(card.question)} size="sm" tone="quiet">
          <Volume2 aria-hidden="true" />
          Hear the question again
        </Button>
      </GlassPanel>
      <GlassPanel
        aria-label={passName(pass)}
        className="flex w-full max-w-2xl flex-col items-center gap-5 px-8 py-8 text-center"
      >
        <div className="text-faint text-xs tracking-wide uppercase">{passName(pass)}</div>
        <p className="text-muted m-0">{passInstruction(pass)}</p>
        {pass === 1 ? (
          <MarkedRewrite rewrite={card.better} transcript={card.said} />
        ) : (
          <RehearseText better={card.better} isPeeking={isPeeking} pass={pass} said={card.said} />
        )}
        {pass === 3 && !result && !isPeeking && (
          <Button onClick={() => peek(registry)} size="sm" tone="ghost">
            Peek at first letters
          </Button>
        )}
        {isPeeking && <p className="text-caption text-muted m-0">{PEEKED_NOTE}</p>}
        {result ? (
          <>
            <RehearseNote result={result} />
            <div className="flex flex-wrap justify-center gap-2">
              <Button onClick={() => again(registry)} tone="secondary">
                Again
              </Button>
              <Button onClick={() => advance(registry)} tone="primary">
                {nextLabel(pass, isLast)}
              </Button>
            </div>
          </>
        ) : (
          <RehearseCapture
            blockedReason={micBlockedReason}
            pass={pass}
            sequence={card.sequence}
            sessionId={card.session_id}
          />
        )}
      </GlassPanel>
    </div>
  );
}
