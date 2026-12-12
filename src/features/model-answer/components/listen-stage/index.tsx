import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { Pause, Play } from 'lucide-react';
import { useContext, useState } from 'react';
import { createPlayback, speechStateAtom } from '@/core/speech';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { sentenceWordings } from '../../helpers/phrase-marks';
import type { ModelAnswer } from '../../types';
import { MarkedSentence } from '../marked-sentence';

type Props = { answer: ModelAnswer; onNext: () => void };

export function ListenStage({ answer, onNext }: Props) {
  const registry = useContext(RegistryContext);
  const speech = useAtomValue(speechStateAtom);
  const [isTextShown, setIsTextShown] = useState(false);
  const isSpeaking = speech.tag === 'speaking' || speech.tag === 'starting';
  const isPaused = speech.tag === 'paused';

  function toggle() {
    const playback = createPlayback(registry);
    if (isSpeaking) playback.pause();
    else if (isPaused) playback.resume();
    else playback.play(answer.sentences.join(' '));
  }

  return (
    <section aria-label="Listen to Eva" className="flex flex-col items-center gap-4 text-center">
      <h2 className="m-0 text-2xl font-bold">How Eva would answer</h2>
      <p className="text-muted leading-copy m-0 max-w-105">
        Listen first. Then catch her phrases and say it with her.
      </p>
      <GlassPanel className="flex w-full max-w-130 flex-col gap-3 px-5 py-4.5 text-left">
        <span className="text-caption text-muted font-semibold">Today’s question</span>
        <p className="m-0 text-lg font-semibold">{answer.question}</p>
        <div>
          <Button onClick={toggle} tone="primary">
            {isSpeaking ? <Pause aria-hidden="true" /> : <Play aria-hidden="true" />}
            {isSpeaking ? 'Pause' : 'Play'}
          </Button>
        </div>
        {isTextShown ? (
          <p className="leading-copy m-0" data-word-lookup>
            {answer.sentences.map((sentence) => (
              <span key={sentence}>
                <MarkedSentence
                  text={sentence}
                  wordings={sentenceWordings(sentence, answer.gaps, answer.phrases_in_it)}
                />{' '}
              </span>
            ))}
          </p>
        ) : (
          <p className="border-line text-muted m-0 rounded-2xl border border-dashed px-4 py-6 text-center">
            The text is hidden while you listen. Listen for the phrases below.
          </p>
        )}
        {answer.phrases_in_it.length > 0 && (
          <div className="flex flex-wrap items-center gap-1.5">
            <span className="text-caption text-muted mr-1 font-semibold">In it</span>
            {answer.phrases_in_it.map((phrase) => (
              <Chip key={phrase}>{phrase}</Chip>
            ))}
          </div>
        )}
      </GlassPanel>
      <div className="flex gap-2.5">
        <Button onClick={() => setIsTextShown(!isTextShown)} tone="secondary">
          {isTextShown ? 'Hide the text' : 'Show the text'}
        </Button>
        <Button onClick={onNext} tone="primary">
          {answer.gaps.length > 0 ? 'Catch the phrases' : 'Shadow it'}
        </Button>
      </div>
    </section>
  );
}
