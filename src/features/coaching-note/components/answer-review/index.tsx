import { RegistryContext, useAtom } from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { Volume2 } from 'lucide-react';
import { useContext } from 'react';
import { createPlayback } from '@/core/speech';
import { Button } from '@/shared/ui/button';
import { MarkedRewrite } from '@/shared/ui/marked-rewrite';
import { answerKey } from '../../helpers/answer-key';
import { answerFailureCopy, type FailureCopy } from '../../helpers/failure-copy';
import { reviewView } from '../../helpers/review-view';
import { retryCoachingAtom } from '../../model/atoms';
import type { AnswerTarget, TurnCoaching, TurnFeedback } from '../../types';
import { FailureLine } from '../failure-line';
import { SayAgain } from '../say-again';

type Props = {
  target: AnswerTarget;
  transcript: string;
  coaching: TurnCoaching | undefined;
};

const PAUSED_COPY: FailureCopy = {
  message: 'Coaching is paused for now because Claude has no quota left. Talking is not affected.',
  command: null,
};

function Why({ feedback }: { feedback: TurnFeedback }) {
  const focus = feedback.focus_feedback[0];
  if (!focus) {
    return <p className="text-caption text-muted m-0">No priority correction was found.</p>;
  }
  return (
    <div className="text-caption text-muted flex flex-col gap-1">
      <p className="m-0" data-word-lookup>
        {focus.explanation}
      </p>
      <p className="m-0" data-word-lookup>
        You said “{focus.original}” · try “{focus.improved}”
      </p>
    </div>
  );
}

function RetryLine(props: { target: AnswerTarget; copy: FailureCopy; actionLabel: string }) {
  const { target, copy, actionLabel } = props;
  const [result, retry] = useAtom(retryCoachingAtom(answerKey(target)));
  const hasFailed = AsyncResult.isFailure(result) && !AsyncResult.isWaiting(result);
  return (
    <div className="text-caption text-muted flex flex-wrap items-center gap-2">
      <FailureLine copy={copy} />
      <Button
        disabled={AsyncResult.isWaiting(result)}
        onClick={() => retry(target)}
        size="sm"
        tone="quiet"
      >
        {actionLabel}
      </Button>
      {hasFailed && <span role="alert">Could not ask again. Please retry.</span>}
    </div>
  );
}

function ReadyReview({
  target,
  transcript,
  feedback,
}: Omit<Props, 'coaching'> & { feedback: TurnFeedback }) {
  const registry = useContext(RegistryContext);
  return (
    <>
      <span className="text-caption text-faint">More natural</span>
      <MarkedRewrite rewrite={feedback.b2_rewrite} transcript={transcript} />
      <Why feedback={feedback} />
      <SayAgain
        target={target}
        trailing={
          <Button
            onClick={() => void createPlayback(registry).play(feedback.b2_rewrite)}
            size="sm"
            tone="quiet"
          >
            <Volume2 aria-hidden="true" />
            Hear it
          </Button>
        }
      />
    </>
  );
}

export function AnswerReview({ target, transcript, coaching }: Props) {
  const view = reviewView(coaching);
  return (
    <section
      aria-label={`Review of answer ${target.sequence}`}
      className="border-line bg-surface flex flex-col gap-2.5 rounded-2xl border px-4.5 py-3.5"
    >
      {view.tag === 'pending' && (
        <p className="text-caption text-muted m-0" role="status">
          Checking your answer…
        </p>
      )}
      {view.tag === 'paused' && (
        <RetryLine actionLabel="Try again" copy={PAUSED_COPY} target={target} />
      )}
      {view.tag === 'failed' && (
        <RetryLine actionLabel="Retry" copy={answerFailureCopy(view.reason)} target={target} />
      )}
      {view.tag === 'ready' && (
        <ReadyReview feedback={view.feedback} target={target} transcript={transcript} />
      )}
    </section>
  );
}
