import { RegistryContext, useAtom } from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { useContext } from 'react';
import type { EarlierPhrase as EarlierPhraseView } from '@/core/phrase-drill';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { EARLIER_ASK, EARLIER_BUBBLE, earlierNote } from '../../helpers/phrase-copy';
import { answerEarlierPhraseAtom, leaveEarlier } from '../../model/daily-phrases';
import { DrillEva } from '../drill-eva';
import { HearButton } from '../hear-button';
import { MarkedPhrase } from '../marked-phrase';
import { PhraseNote } from '../phrase-note';
import { SpokenAnswer } from '../spoken-answer';

type Props = { phrase: EarlierPhraseView; micBlockedReason: string | null };

function EarlierResult({ phrase }: { phrase: EarlierPhraseView }) {
  const registry = useContext(RegistryContext);
  if (phrase.result === null) return null;
  const { passed, title, note } = earlierNote(phrase.phrase, phrase.result);
  return (
    <>
      {phrase.result.answer && <p className="text-muted m-0">You said: “{phrase.result.answer}”</p>}
      <PhraseNote passed={passed} title={title}>
        <p className="m-0 flex items-center gap-2 text-base">
          <MarkedPhrase forms={phrase.forms} text={phrase.sentence} />
          <HearButton label="Hear it" text={phrase.sentence} />
        </p>
        <span className="text-caption text-muted">{note}</span>
      </PhraseNote>
      <div className="flex justify-end">
        <Button onClick={() => leaveEarlier(registry)} tone="primary">
          Next
        </Button>
      </div>
    </>
  );
}

export function EarlierPhrase({ phrase, micBlockedReason }: Props) {
  const [answering, answer] = useAtom(answerEarlierPhraseAtom);
  const isSaving = AsyncResult.isWaiting(answering);
  const { position, prompt } = phrase;
  return (
    <>
      <DrillEva label="Eva" text={EARLIER_BUBBLE} />
      <GlassPanel
        aria-label={EARLIER_ASK}
        className="flex flex-1 flex-col gap-4 rounded-3xl px-12 py-7"
      >
        <span className="text-faint text-xs tracking-wide uppercase">{EARLIER_ASK}</span>
        <p
          className="m-0 text-2xl leading-snug font-semibold"
          lang={prompt.native_language ?? 'en'}
        >
          {prompt.text}
        </p>
        {phrase.result === null ? (
          <>
            <SpokenAnswer
              answerKey={`phrase-earlier:${position}`}
              isSaving={isSaving}
              micBlockedReason={micBlockedReason}
              onAnswer={(text, input) => answer({ position, answer: text, input })}
            />
            <div className="flex justify-end">
              <Button
                disabled={isSaving}
                onClick={() => answer({ position, answer: null, input: 'typed' })}
                tone="secondary"
              >
                Show me
              </Button>
            </div>
          </>
        ) : (
          <EarlierResult phrase={phrase} />
        )}
      </GlassPanel>
    </>
  );
}
