import { RegistryContext, useAtom } from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { useContext, useEffect } from 'react';
import type { DrillNext, PhraseDrillItem, PhraseDrillView } from '@/core/phrase-drill';
import { createPlayback } from '@/core/speech';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { bubbleText, RETRY_NOTE, stepName } from '../../helpers/drill-copy';
import {
  type DrillKey,
  type DrillShown,
  showNextStep,
  submitDrillAnswerAtom,
} from '../../model/run';
import { DrillEva } from '../drill-eva';
import { DrillResult } from '../drill-result';
import { FillStep } from '../fill-step';
import { HearButton } from '../hear-button';
import { LearnStep } from '../learn-step';
import { SayStep } from '../say-step';

type Props = {
  runKey: DrillKey;
  view: PhraseDrillView;
  item: PhraseDrillItem;
  step: DrillNext;
  shown: DrillShown | null;
  micBlockedReason: string | null;
};

function useQuestionAloud(question: string, isSay: boolean, stepKey: string) {
  const registry = useContext(RegistryContext);
  // biome-ignore lint/correctness/useExhaustiveDependencies: Eva asks once when the step opens.
  useEffect(() => {
    if (!isSay) return;
    const playback = createPlayback(registry);
    playback.play(question);
    return () => playback.stop();
  }, [registry, isSay, stepKey]);
}

export function DrillStage({ runKey, view, item, step, shown, micBlockedReason }: Props) {
  const registry = useContext(RegistryContext);
  const [submitted, submit] = useAtom(submitDrillAnswerAtom);
  const stepKey = `${view.session_id}:${step.item}:${step.step}:${step.try_number}`;
  const isSay = step.step === 'say';
  useQuestionAloud(item.question, isSay && shown === null, stepKey);
  const answered = shown?.answered ?? null;
  return (
    <>
      <DrillEva label="Eva" text={bubbleText(step.step, item.question)}>
        {isSay && <HearButton label="Hear the question again" text={item.question} />}
      </DrillEva>
      <GlassPanel
        aria-label={stepName(step.step)}
        className="flex flex-1 flex-col gap-4 rounded-3xl px-12 py-7"
      >
        <div className="flex items-center gap-3">
          <span className="text-faint text-xs tracking-wide uppercase">{stepName(step.step)}</span>
          {step.try_number === 2 && (
            <span className="text-caption text-warn-text font-semibold">{RETRY_NOTE}</span>
          )}
        </div>
        {step.step === 'learn' && (
          <LearnStep
            item={item}
            source={
              view.session_id === null ? null : { sessionId: view.session_id, item: step.item }
            }
            onContinue={() => submit({ key: runKey, view, step, answer: '' })}
          />
        )}
        {step.step === 'fill' && (
          <FillStep
            after={item.gap_after}
            before={item.gap_before}
            draftKey={stepKey}
            filled={answered?.expected ?? null}
            intro="Type the phrase that fits. Change its form if the sentence needs it."
            isSaving={AsyncResult.isWaiting(submitted)}
            onSubmit={(answer) => submit({ key: runKey, view, step, answer })}
          />
        )}
        {isSay && (
          <SayStep
            captureKey={stepKey}
            isOpen={answered === null}
            item={item}
            micBlockedReason={micBlockedReason}
            runKey={runKey}
            step={step}
            view={view}
          />
        )}
        {answered !== null && (
          <DrillResult
            answered={answered}
            item={item}
            onNext={() => showNextStep(registry, runKey)}
            step={step.step}
          />
        )}
      </GlassPanel>
    </>
  );
}
