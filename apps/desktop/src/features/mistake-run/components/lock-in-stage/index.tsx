import { RegistryContext, useAtom, useAtomValue } from '@effect/atom-react';
import { Effect } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { Volume2 } from 'lucide-react';
import { useContext } from 'react';
import type { InputKind, LockInCard, LockInView } from '@/core/mistakes';
import { createPlayback } from '@/core/speech';
import { useShownCalque } from '@/core/translation-settings';
import { Button } from '@/shared/ui/button';
import { CalqueNote } from '@/shared/ui/calque-note';
import { ContrastPair } from '@/shared/ui/contrast-pair';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { MarkedRewrite } from '@/shared/ui/marked-rewrite';
import { MarkedTyped } from '@/shared/ui/marked-typed';
import { cardKey, instruction, RETRY_QUEUED_NOTE, roundName } from '../../helpers/lock-in-copy';
import { hearAnswer, heardAtom } from '../../model/atoms';
import {
  type LockInShown,
  saveLockInAnswer,
  showLockInAnswerAtom,
  showNextCard,
  submitLockInAnswerAtom,
} from '../../model/lock-in';
import { ChooseAnswer } from '../choose-answer';
import { FixAnswer } from '../fix-answer';
import { FixItAnswer } from '../fix-it-answer';
import { GapAnswer } from '../gap-answer';
import { SpokenAnswer } from '../spoken-answer';

type Props = {
  view: LockInView;
  shown: LockInShown | null;
  micBlockedReason: string | null;
};

const NOTE =
  'border-ok-line bg-ok-bg rounded-control flex w-full max-w-xl flex-col gap-1.5 border px-5 py-4 text-left';

function AnswerInput({
  card,
  view,
  micBlockedReason,
}: {
  card: LockInCard;
  view: LockInView;
  micBlockedReason: string | null;
}) {
  const registry = useContext(RegistryContext);
  const [submitted, submit] = useAtom(submitLockInAnswerAtom);
  const [showing, show] = useAtom(showLockInAnswerAtom);
  const isSaving = AsyncResult.isWaiting(submitted) || AsyncResult.isWaiting(showing);
  const key = cardKey(view.lock_in_id, card.round, card.mistake_id, card.is_retry);
  const base = { sessionId: view.session_id, lockInId: view.lock_in_id, card };
  function send(answer: string, input: InputKind = 'typed') {
    submit({ ...base, answer, input });
  }
  const speech = (
    <SpokenAnswer
      blockedReason={micBlockedReason}
      isSaving={isSaving}
      question={card.question}
      recordLabel={card.round === 0 ? 'Say it' : undefined}
      target={{
        key,
        onTranscript: (transcript) =>
          card.round === 0 && card.fix
            ? Effect.sync(() => hearAnswer(registry, key, transcript))
            : saveLockInAnswer(registry, { ...base, answer: transcript, input: 'spoken' }),
      }}
    />
  );
  if (card.round === 0 && card.fix) {
    return (
      <FixItAnswer
        draftKey={key}
        isSaving={isSaving}
        onShow={() => show(base)}
        onSubmit={send}
        prompt={card.fix}
        speech={speech}
      />
    );
  }
  if (card.round === 1) {
    return (
      <ChooseAnswer
        context={card.context}
        isSaving={isSaving}
        onSubmit={send}
        options={card.options}
      />
    );
  }
  if (card.round === 2 && card.sentence) {
    return (
      <GapAnswer
        draftKey={key}
        isEditable
        isSaving={isSaving}
        keep={null}
        onSubmit={send}
        sentence={card.sentence}
      />
    );
  }
  if (card.round === 3) {
    return <FixAnswer draftKey={key} isSaving={isSaving} onSubmit={send} said={card.said} />;
  }
  return speech;
}

function Outcome({ view, shown }: { view: LockInView; shown: LockInShown }) {
  const registry = useContext(RegistryContext);
  const { card, result } = shown;
  const key = cardKey(view.lock_in_id, card.round, card.mistake_id, card.is_retry);
  const heard = useAtomValue(heardAtom(key));
  const calque = useShownCalque(result.calque);
  return (
    <>
      {card.round === 2 && card.sentence && (
        <GapAnswer
          draftKey={key}
          isEditable={false}
          isSaving={false}
          keep={result.keep}
          onSubmit={() => undefined}
          sentence={card.sentence}
        />
      )}
      <div className={NOTE} role="status">
        <b>{result.note}</b>
        {result.typed && (
          <>
            <span className="text-muted">You wrote:</span>
            <MarkedTyped words={result.typed} />
            <span className="text-muted">Keep:</span>
          </>
        )}
        <MarkedRewrite rewrite={result.keep} transcript={card.said} />
        {result.said ? (
          <>
            <span className="text-muted">You said:</span>
            <MarkedTyped words={result.said} />
          </>
        ) : (
          heard && <span className="text-muted">You said: “{heard}”</span>
        )}
        {result.explanation && <p className="text-muted leading-copy m-0">{result.explanation}</p>}
        {calque && <CalqueNote {...calque} />}
        <ContrastPair lines={result.contrast} />
        {result.retry_queued && <span className="text-muted">{RETRY_QUEUED_NOTE}</span>}
        <div>
          <Button
            onClick={() => void createPlayback(registry).play(result.keep)}
            size="sm"
            tone="quiet"
          >
            <Volume2 aria-hidden="true" />
            Hear it
          </Button>
        </div>
      </div>
      <Button onClick={() => showNextCard(registry, view.session_id)} tone="primary">
        Next
      </Button>
    </>
  );
}

export function LockInStage({ view, shown, micBlockedReason }: Props) {
  const card = shown?.card ?? view.card;
  if (card === null) return null;
  return (
    <GlassPanel
      aria-label={roundName(card.round)}
      className="flex flex-1 flex-col items-center justify-center gap-6 px-10 py-10 text-center"
    >
      <div className="text-faint text-xs tracking-wide uppercase">{roundName(card.round)}</div>
      {card.question && <p className="text-muted m-0">Eva asked: {card.question}</p>}
      {card.round >= 2 && <p className="m-0">In the conversation you said: “{card.said}”</p>}
      <p className="text-faint m-0 text-xs">{instruction(card.round, card.is_retry)}</p>
      {shown ? (
        <Outcome shown={shown} view={view} />
      ) : (
        <AnswerInput card={card} micBlockedReason={micBlockedReason} view={view} />
      )}
    </GlassPanel>
  );
}
