import { RegistryContext, useAtom } from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { useContext } from 'react';
import type { DailyPhrasesView, NextPhraseStep, PhraseCard } from '@/core/phrase-drill';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { bubbleText, FILL_INTRO, stageName } from '../../helpers/phrase-copy';
import { answerDailyPhraseAtom, leaveUseStageAtom, showNextStep } from '../../model/daily-phrases';
import { DrillEva } from '../drill-eva';
import { FillStep } from '../fill-step';
import { HearButton } from '../hear-button';
import { PhraseBuild } from '../phrase-build';
import { PhraseFillResult } from '../phrase-fill-result';
import { PhraseMeet } from '../phrase-meet';
import { PhraseUse } from '../phrase-use';

type Props = {
  view: DailyPhrasesView;
  card: PhraseCard;
  step: NextPhraseStep;
  isAnswered: boolean;
  micBlockedReason: string | null;
};

export function PhrasesStage({ view, card, step, isAnswered, micBlockedReason }: Props) {
  const registry = useContext(RegistryContext);
  const [answering, answer] = useAtom(answerDailyPhraseAtom);
  const [leaving, leave] = useAtom(leaveUseStageAtom);
  const isSaving = AsyncResult.isWaiting(answering) || AsyncResult.isWaiting(leaving);
  const { position } = step;
  const { material } = card;
  function send(stage: NextPhraseStep['stage'], text: string | null) {
    answer({ position, stage, answer: text, input: 'typed' });
  }
  return (
    <>
      <DrillEva label="Eva" text={bubbleText(step.stage, material.question)}>
        {step.stage === 'use' && (
          <HearButton label="Hear the question again" text={material.question} />
        )}
      </DrillEva>
      <GlassPanel
        aria-label={stageName(step.stage)}
        className="flex flex-1 flex-col gap-4 rounded-3xl px-12 py-7"
      >
        <span className="text-faint text-xs tracking-wide uppercase">{stageName(step.stage)}</span>
        {step.stage === 'meet' && (
          <PhraseMeet
            isLast={position === view.entries.length - 1}
            isSaving={isSaving}
            material={material}
            onNext={() => send('meet', null)}
          />
        )}
        {step.stage === 'build' && (
          <PhraseBuild
            card={card}
            isAnswered={isAnswered}
            isSaving={isSaving}
            micBlockedReason={micBlockedReason}
            onAnswer={(text) => send('build', text)}
            onNext={() => showNextStep(registry)}
          />
        )}
        {step.stage === 'fill' && (
          <>
            <FillStep
              after={material.gap.after}
              before={material.gap.before}
              draftKey={`phrase-fill:${position}`}
              filled={isAnswered ? material.gap.answer : null}
              intro={FILL_INTRO}
              isSaving={isSaving}
              onShow={() => send('fill', null)}
              onSubmit={(text) => send('fill', text)}
              startsWith={material.hint}
            />
            {isAnswered && <PhraseFillResult card={card} onNext={() => showNextStep(registry)} />}
          </>
        )}
        {step.stage === 'use' && (
          <PhraseUse
            card={card}
            isAnswered={isAnswered && card.use_result.answer !== null}
            isSaving={isSaving}
            micBlockedReason={micBlockedReason}
            onNext={() => leave(position)}
            onTryAgain={() => showNextStep(registry)}
            onAnswer={(text, input) => answer({ position, stage: 'use', answer: text, input })}
          />
        )}
      </GlassPanel>
    </>
  );
}
