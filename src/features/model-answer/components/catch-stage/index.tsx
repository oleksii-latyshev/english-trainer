import { useAtom } from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { Check } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { Input } from '@/shared/ui/input';
import { wrongGapLine } from '../../helpers/answer-copy';
import { gapWording } from '../../helpers/phrase-marks';
import { checkGapsAtom } from '../../model/atoms';
import type { AnswerGap, GapOutcome, ModelAnswer } from '../../types';
import { HearButton } from '../hear-button';

type Props = { answer: ModelAnswer; onNext: () => void };

function gapOf(answer: ModelAnswer, sentence: number): [AnswerGap, number] | null {
  const position = answer.gaps.findIndex((gap) => gap.sentence === sentence);
  const gap = answer.gaps[position];
  return gap === undefined ? null : [gap, position];
}

export function CatchStage({ answer, onNext }: Props) {
  const [checking, check] = useAtom(checkGapsAtom);
  const [typed, setTyped] = useState<ReadonlyMap<number, string>>(new Map());
  const [outcomes, setOutcomes] = useState<ReadonlyMap<number, GapOutcome>>(new Map());
  const [isRevealed, setIsRevealed] = useState(false);
  const [hasChecked, setHasChecked] = useState(false);
  const attempts = answer.gaps
    .map((_, index) => ({ index, typed: (typed.get(index) ?? '').trim() }))
    .filter((attempt) => attempt.typed !== '' && outcomes.get(attempt.index)?.correct !== true);
  const wrong = [...outcomes.entries()]
    .filter(([, outcome]) => !outcome.correct)
    .sort(([left], [right]) => left - right);

  function edit(index: number, value: string) {
    setTyped(new Map(typed).set(index, value));
    const next = new Map(outcomes);
    if (next.get(index)?.correct === false) next.delete(index);
    setOutcomes(next);
  }

  function runCheck() {
    check({
      attempts,
      onChecked: (checked) => {
        setOutcomes(new Map([...outcomes, ...checked]));
        setHasChecked(true);
      },
    });
  }

  return (
    <section aria-label="Catch the phrases" className="flex flex-col items-center gap-4">
      <h2 className="m-0 text-2xl font-bold">Catch the phrases</h2>
      <p className="text-muted leading-copy m-0 max-w-105 text-center">
        Type what Eva said in each gap. Tap a sentence’s speaker to hear it again.
      </p>
      <GlassPanel className="flex w-full max-w-130 flex-col gap-3 px-5 py-4.5">
        {answer.sentences.map((sentence, sentenceIndex) => {
          const found = gapOf(answer, sentenceIndex);
          return (
            <div className="flex items-start gap-2.5" key={sentence}>
              <HearButton label="Hear this sentence" text={sentence} />
              <p className="leading-copy m-0 flex flex-wrap items-center gap-x-1 text-left">
                {found === null ? (
                  sentence
                ) : (
                  <GapSentence
                    gap={found[0]}
                    sentence={sentence}
                    isRevealed={isRevealed}
                    onEdit={(value) => edit(found[1], value)}
                    outcome={outcomes.get(found[1])}
                    position={found[1]}
                    value={typed.get(found[1]) ?? ''}
                  />
                )}
              </p>
            </div>
          );
        })}
        {wrong.map(([index, outcome]) => (
          <p className="text-caption text-muted m-0" key={index} role="status">
            {wrongGapLine(index + 1, outcome.typed, outcome.answer)}
          </p>
        ))}
      </GlassPanel>
      <div className="flex gap-2.5">
        {!isRevealed && (
          <Button onClick={() => setIsRevealed(true)} tone="secondary">
            Show the answers
          </Button>
        )}
        <Button
          disabled={attempts.length === 0}
          onClick={runCheck}
          pending={AsyncResult.isWaiting(checking)}
          tone={hasChecked || isRevealed ? 'secondary' : 'primary'}
        >
          Check
        </Button>
        {(hasChecked || isRevealed) && (
          <Button onClick={onNext} tone="primary">
            Next: Shadow it
          </Button>
        )}
      </div>
    </section>
  );
}

type GapSentenceProps = {
  sentence: string;
  gap: AnswerGap;
  position: number;
  value: string;
  outcome: GapOutcome | undefined;
  isRevealed: boolean;
  onEdit: (value: string) => void;
};

function GapSlot({
  sentence,
  gap,
  position,
  value,
  outcome,
  isRevealed,
  onEdit,
}: GapSentenceProps) {
  if (outcome?.correct === true) {
    return (
      <span data-gap-state="correct">
        <Chip size="md" tone="success">
          <Check aria-hidden="true" className="mr-1 inline size-3.5" />
          {outcome.answer}
        </Chip>
      </span>
    );
  }
  if (isRevealed) {
    return (
      <span data-gap-state="shown">
        <Chip size="md">{gapWording(sentence, gap)}</Chip>
      </span>
    );
  }
  return (
    <Input
      appearance="inline"
      aria-invalid={outcome?.correct === false || undefined}
      aria-label={`Gap ${position + 1}`}
      onChange={(event) => onEdit(event.target.value)}
      value={value}
    />
  );
}

function GapSentence(props: GapSentenceProps) {
  return (
    <>
      <span>{props.gap.before}</span>
      <GapSlot {...props} />
      <span>{props.gap.after}</span>
    </>
  );
}
