import { useAtom, useAtomMount } from '@effect/atom-react';
import { Effect } from 'effect';
import type { PhraseCard } from '@/core/phrase-drill';
import { Button } from '@/shared/ui/button';
import { type ChipMark, ChoiceChip } from '@/shared/ui/choice-chip';
import {
  acceptedBuilds,
  alsoAccepted,
  buildInstruction,
  buildMissNote,
  buildNote,
  materialSourceLabel,
  placedAnswer,
  placedMarks,
  poolIndexes,
  SAY_IT_ONCE,
} from '../../helpers/phrase-copy';
import { buildPromptsAtom, placedWordsAtom, spokenBuildAtom } from '../../model/daily-phrases';
import { DrillCapture } from '../drill-capture';
import { HearButton } from '../hear-button';
import { MarkedPhrase } from '../marked-phrase';
import { PhraseNote } from '../phrase-note';

function markOf(isChecked: boolean, isRight: boolean | undefined): ChipMark {
  if (!isChecked) return 'none';
  return isRight ? 'ok' : 'warn';
}

type Props = {
  card: PhraseCard;
  isAnswered: boolean;
  isSaving: boolean;
  micBlockedReason: string | null;
  onAnswer: (answer: string | null) => void;
  onNext: () => void;
};

function BuildPrompt({ card }: { card: PhraseCard }) {
  const { material, build_prompt: prompt } = card;
  if (prompt.native_language === null) {
    return <p className="text-muted m-0">{buildInstruction(prompt.text)}</p>;
  }
  return (
    <div className="flex flex-col gap-1.5">
      <p className="text-muted m-0 text-sm">
        Say it in English with <b className="text-accent-text">{material.phrase}</b>
      </p>
      <p className="leading-copy m-0 text-xl font-semibold">{prompt.text}</p>
      <p className="text-faint m-0 text-xs">{materialSourceLabel(material)}</p>
    </div>
  );
}

function BuildResult({ card, micBlockedReason }: Pick<Props, 'card' | 'micBlockedReason'>) {
  const { material, build } = card;
  const key = `phrase-build:${card.position}`;
  const [said, setSaid] = useAtom(spokenBuildAtom(key));
  if (build === null) return null;
  const isShown = build.answer === null;
  const reason =
    !isShown && !build.passed && build.answer ? buildMissNote(material, build.answer) : null;
  const also = alsoAccepted(material);
  return (
    <>
      <PhraseNote passed={build.passed} title={buildNote(isShown, build.passed)}>
        {reason && <p className="text-muted m-0 text-sm">{reason}</p>}
        <p className="m-0">
          <MarkedPhrase forms={material.forms} text={material.build_sentence} />
        </p>
        <p className="text-caption text-muted m-0">
          {also ? `${also}. ${SAY_IT_ONCE}` : SAY_IT_ONCE}
        </p>
      </PhraseNote>
      <div className="flex items-center justify-center gap-3">
        <HearButton label="Hear it" showLabel text={material.build_sentence} />
      </div>
      <DrillCapture
        blockedReason={micBlockedReason}
        idleHint="Say it aloud"
        target={{ key, onTranscript: (transcript) => Effect.sync(() => setSaid(transcript)) }}
      />
      {said !== '' && (
        <p className="text-muted m-0 text-center" role="status">
          You said: “{said}”
        </p>
      )}
    </>
  );
}

export function PhraseBuild({
  card,
  isAnswered,
  isSaving,
  micBlockedReason,
  onAnswer,
  onNext,
}: Props) {
  useAtomMount(buildPromptsAtom);
  const { material, build } = card;
  const words = material.build_words;
  const [placed, setPlaced] = useAtom(placedWordsAtom(`${card.position}`));
  const pool = poolIndexes(words, placed);
  const isChecked = isAnswered && build !== null && build.answer !== null;
  const marks = placedMarks(words, placed, acceptedBuilds(material));
  return (
    <>
      <BuildPrompt card={card} />
      <ul
        aria-label="Your sentence"
        className="border-line bg-surface-2 rounded-control m-0 flex min-h-14 list-none flex-wrap items-center gap-2 border border-dashed p-3"
      >
        {placed.map((index, at) => (
          <li key={index}>
            <ChoiceChip
              mark={markOf(isChecked, marks[at])}
              disabled={isSaving || isAnswered}
              isSelected
              onSelect={() => setPlaced(placed.filter((item) => item !== index))}
            >
              {words[index]}
            </ChoiceChip>
          </li>
        ))}
      </ul>
      {!isAnswered && (
        <ul aria-label="Words" className="m-0 flex list-none flex-wrap gap-2 p-0">
          {pool.map((index) => (
            <li key={index}>
              <ChoiceChip
                disabled={isSaving}
                isSelected={false}
                onSelect={() => setPlaced([...placed, index])}
              >
                {words[index]}
              </ChoiceChip>
            </li>
          ))}
        </ul>
      )}
      {!isAnswered && (
        <div className="flex justify-end gap-3">
          <Button disabled={isSaving} onClick={() => onAnswer(null)} tone="secondary">
            Show me
          </Button>
          <Button
            disabled={placed.length === 0}
            onClick={() => onAnswer(placedAnswer(words, placed))}
            pending={isSaving}
            tone="primary"
          >
            Check
          </Button>
        </div>
      )}
      {isAnswered && build !== null && (
        <>
          <BuildResult card={card} micBlockedReason={micBlockedReason} />
          <div className="flex justify-end">
            <Button onClick={onNext} tone="primary">
              Next
            </Button>
          </div>
        </>
      )}
    </>
  );
}
