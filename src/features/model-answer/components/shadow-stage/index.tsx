import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { Volume2 } from 'lucide-react';
import { useContext, useState } from 'react';
import { createPlayback } from '@/core/speech';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { Notice } from '@/shared/ui/notice';
import { ProgressBar } from '@/shared/ui/progress-bar';
import { sentenceWordings } from '../../helpers/phrase-marks';
import { keyedWords } from '../../helpers/shadow-words';
import { clearShadowOutcome, shadowOutcomeAtom } from '../../model/shadow';
import type { ModelAnswer } from '../../types';
import { MarkedSentence } from '../marked-sentence';
import { ShadowCapture } from '../shadow-capture';

type Props = { answer: ModelAnswer; micBlockedReason: string | null; onDone: () => void };

const SLOWER_RATE = 0.7;

export function ShadowStage({ answer, micBlockedReason, onDone }: Props) {
  const registry = useContext(RegistryContext);
  const outcome = useAtomValue(shadowOutcomeAtom);
  const [index, setIndex] = useState(0);
  const total = answer.sentences.length;
  const sentence = answer.sentences[index] ?? '';
  const current = outcome !== null && outcome.index === index ? outcome : null;
  const isLast = index >= total - 1;

  function hear(rate?: number) {
    createPlayback(registry).play(sentence, undefined, undefined, undefined, rate);
  }

  function next() {
    clearShadowOutcome(registry);
    if (isLast) onDone();
    else setIndex(index + 1);
  }

  return (
    <section aria-label="Shadow Eva" className="flex flex-col items-center gap-4">
      <div className="flex w-full max-w-130 flex-col items-center gap-1.5">
        <span className="text-caption text-muted font-semibold">
          Sentence {index + 1} of {total}
        </span>
        <ProgressBar className="w-full" label="Shadowing progress" max={total} value={index} />
      </div>
      <GlassPanel className="flex w-full max-w-130 flex-col items-center gap-3 px-5 py-4.5 text-center">
        <p className="leading-copy m-0 text-xl font-semibold" data-word-lookup>
          <MarkedSentence
            text={sentence}
            wordings={sentenceWordings(sentence, answer.gaps, answer.phrases_in_it)}
          />
        </p>
        <div className="flex gap-2">
          <Button onClick={() => hear()} tone="secondary">
            <Volume2 aria-hidden="true" />
            Hear it
          </Button>
          <Button onClick={() => hear(SLOWER_RATE)} tone="secondary">
            Slower
          </Button>
        </div>
      </GlassPanel>
      {current === null && <ShadowCapture blockedReason={micBlockedReason} index={index} />}
      {current?.tag === 'failed' && (
        <Notice className="rounded-control max-w-xl border" role="alert" tone="warn">
          Could not check your take. Please try again.
        </Notice>
      )}
      {current?.tag === 'checked' && (
        <GlassPanel
          aria-label="Your take"
          className="bg-ok-soft flex w-full max-w-130 flex-col gap-1.5 px-5 py-4"
        >
          <b className="text-ok-text">
            {current.take.heard} of {current.take.total} words
          </b>
          <p className="leading-copy m-0">
            {keyedWords(current.take.words).map((word) => (
              <span
                className={word.heard ? undefined : 'text-warn-text underline decoration-dotted'}
                data-heard={word.heard}
                key={word.key}
              >
                {word.text}{' '}
              </span>
            ))}
          </p>
          <p className="text-caption text-muted m-0">You said: “{current.heard}”</p>
        </GlassPanel>
      )}
      {current !== null && (
        <div className="flex gap-2.5">
          <Button onClick={() => clearShadowOutcome(registry)} tone="secondary">
            Again
          </Button>
          <Button onClick={next} tone="primary">
            {isLast ? 'Finish' : 'Next sentence'}
          </Button>
        </div>
      )}
    </section>
  );
}
