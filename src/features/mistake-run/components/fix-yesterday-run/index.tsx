import {
  RegistryContext,
  useAtom,
  useAtomMount,
  useAtomRefresh,
  useAtomValue,
} from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { useContext, useEffect, useRef } from 'react';
import type { FixYesterdayCard } from '@/core/mistakes';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { Notice } from '@/shared/ui/notice';
import {
  currentCard,
  FIX_INSTRUCTION,
  fixKey,
  NOTHING_TO_FIX,
  phaseOf,
  progressLine,
  SAY_INSTRUCTION,
  saidLine,
} from '../../helpers/fix-yesterday-copy';
import {
  answerFixYesterdayAtom,
  fixYesterdayLoadAtom,
  fixYesterdayPinAtom,
  fixYesterdayViewAtom,
  nextFixYesterdayAtom,
  saveFixYesterdayAnswer,
  saveFixYesterdaySaid,
} from '../../model/fix-yesterday';
import { spokenEffectsAtom, spokenGuardAtom } from '../../model/spoken';
import { FixItAnswer } from '../fix-it-answer';
import { FixYesterdayOutcome } from '../fix-yesterday-outcome';
import { SpokenAnswer } from '../spoken-answer';

type Props = {
  micBlockedReason: string | null;
  onDone: () => void;
};

type CardProps = {
  card: FixYesterdayCard;
  heading: string;
  micBlockedReason: string | null;
};

function FixCard({ card, heading, micBlockedReason }: CardProps) {
  const registry = useContext(RegistryContext);
  const [answering, answer] = useAtom(answerFixYesterdayAtom);
  const [moving, next] = useAtom(nextFixYesterdayAtom);
  const isSaving = AsyncResult.isWaiting(answering) || AsyncResult.isWaiting(moving);
  const phase = phaseOf(card);
  const { position, prompt, result } = card;
  const said = saidLine(card);

  return (
    <GlassPanel
      aria-label="Fix yesterday"
      className="flex flex-1 flex-col items-center justify-center gap-6 px-10 py-10 text-center"
    >
      <div className="text-faint text-xs tracking-wide uppercase">{heading}</div>
      {prompt.question && (
        <p className="text-muted m-0" data-word-lookup>
          Eva asked: {prompt.question}
        </p>
      )}
      <p className="text-faint m-0 text-xs">
        {phase === 'fix' ? FIX_INSTRUCTION : SAY_INSTRUCTION}
      </p>
      {phase === 'fix' || result === null ? (
        <FixItAnswer
          draftKey={fixKey(position, 'fix')}
          isSaving={isSaving}
          onShow={() => answer({ position, answer: null, input: 'typed' })}
          onSubmit={(text) => answer({ position, answer: text, input: 'typed' })}
          prompt={prompt}
          speech={
            <SpokenAnswer
              blockedReason={micBlockedReason}
              isSaving={isSaving}
              question={prompt.question}
              recordLabel="Say it"
              target={{
                key: fixKey(position, 'fix'),
                onTranscript: (transcript) =>
                  saveFixYesterdayAnswer(registry, {
                    position,
                    answer: transcript,
                    input: 'spoken',
                  }),
              }}
            />
          }
        />
      ) : (
        <>
          <FixYesterdayOutcome result={result} said={prompt.prefill} />
          {phase === 'say' && (
            <SpokenAnswer
              blockedReason={micBlockedReason}
              isSaving={isSaving}
              question={prompt.question}
              recordLabel="Say it aloud"
              target={{
                key: fixKey(position, 'say'),
                onTranscript: (transcript) => saveFixYesterdaySaid(registry, position, transcript),
              }}
            />
          )}
          {said && (
            <p className="text-muted m-0" role="status">
              {said}
            </p>
          )}
          <Button
            disabled={isSaving}
            onClick={() => next({ position, isSaid: phase === 'said' })}
            tone={phase === 'said' ? 'primary' : 'secondary'}
          >
            Next
          </Button>
        </>
      )}
    </GlassPanel>
  );
}

export function FixYesterdayRun({ micBlockedReason, onDone }: Props) {
  useAtomMount(spokenEffectsAtom);
  useAtomMount(spokenGuardAtom);
  const load = useAtomValue(fixYesterdayLoadAtom);
  const reload = useAtomRefresh(fixYesterdayLoadAtom);
  const view = useAtomValue(fixYesterdayViewAtom);
  const pinned = useAtomValue(fixYesterdayPinAtom);
  const card = view === null ? null : currentCard(view, pinned);
  const isFinished = view !== null && view.cards.length > 0 && card === null;
  const finish = useRef(onDone);
  finish.current = onDone;

  useEffect(() => {
    if (isFinished) finish.current();
  }, [isFinished]);

  if (view === null) {
    if (AsyncResult.isFailure(load)) {
      return (
        <Notice
          className="rounded-control flex items-center gap-3 border"
          role="alert"
          tone="quiet"
        >
          <span className="flex-1">Could not open Fix yesterday.</span>
          <Button onClick={reload} size="sm" tone="secondary">
            Try again
          </Button>
        </Notice>
      );
    }
    return (
      <Notice role="status" tone="quiet">
        Opening Fix yesterday…
      </Notice>
    );
  }
  if (view.cards.length === 0) {
    return (
      <Notice className="rounded-control flex items-center gap-3 border" role="status" tone="quiet">
        <span className="flex-1">{NOTHING_TO_FIX}</span>
        <Button onClick={onDone} size="sm" tone="primary">
          Next
        </Button>
      </Notice>
    );
  }
  if (card === null) return null;
  return (
    <FixCard
      card={card}
      heading={progressLine(view, card)}
      key={card.position}
      micBlockedReason={micBlockedReason}
    />
  );
}
