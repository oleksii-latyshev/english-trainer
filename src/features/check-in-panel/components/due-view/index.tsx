import { useAtomMount, useAtomValue } from '@effect/atom-react';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import { InfoCard } from '@/shared/ui/info-card';
import { Notice } from '@/shared/ui/notice';
import { nextReviewLine } from '../../helpers/review-copy';
import {
  dueAnsweredAtom,
  dueErrorAtom,
  dueFinishedAtom,
  dueQuestionAtom,
  dueRemainingAtom,
  dueResultAtom,
  dueTotalAtom,
  dueWatcherAtom,
} from '../../model/due';
import { usePanelCommands } from '../../model/use-panel';
import { AnswerMic } from '../answer-mic';
import { PanelFrame } from '../panel-frame';
import { PanelFooter } from '../panel-frame/footer';

function Result() {
  const commands = usePanelCommands();
  const result = useAtomValue(dueResultAtom);
  const hasMore = useAtomValue(dueRemainingAtom);
  if (result === null) return null;
  const isRemembered = result.saved_response === 'remembered';
  return (
    <>
      <InfoCard label="You said">
        <p className="text-body m-0">“{result.transcript}”</p>
        <p className="text-muted m-0 text-xs">It was: {result.target}</p>
      </InfoCard>
      <div className="flex items-center gap-2">
        <Chip size="md" tone={isRemembered ? 'success' : 'neutral'}>
          {isRemembered ? 'Remembered' : 'Not yet'}
        </Chip>
        <span className="text-faint text-xs">{nextReviewLine(result.interval_days)}</span>
      </div>
      <div className="flex gap-2">
        {hasMore && (
          <Button className="flex-1" onClick={commands.nextDue} tone="primary">
            Next one
          </Button>
        )}
        <Button className="flex-1" onClick={commands.home} tone="secondary">
          {hasMore ? "That's enough for now" : 'Done'}
        </Button>
      </div>
    </>
  );
}

function Question() {
  const question = useAtomValue(dueQuestionAtom);
  const result = useAtomValue(dueResultAtom);
  const answered = useAtomValue(dueAnsweredAtom);
  const total = useAtomValue(dueTotalAtom);
  if (question === null) return null;
  const position = result === null ? answered.length + 1 : answered.length;
  return (
    <>
      <p className="text-faint m-0 text-xs">
        {`${position} of ${Math.max(total, position)} · answer aloud`}
      </p>
      <p className="m-0 text-xl leading-snug font-bold">{question.cue}</p>
      {result === null ? (
        <AnswerMic hint="Tap the mic, say it, tap again" untilStopped />
      ) : (
        <Result />
      )}
    </>
  );
}

export function DueView() {
  const commands = usePanelCommands();
  useAtomMount(dueWatcherAtom);
  const question = useAtomValue(dueQuestionAtom);
  const isFinished = useAtomValue(dueFinishedAtom);
  const error = useAtomValue(dueErrorAtom);
  return (
    <PanelFrame subtitle="From your review schedule" title="Due today">
      {error !== '' && (
        <Notice role="alert" tone="warn">
          {error}
        </Notice>
      )}
      {question === null && isFinished && (
        <>
          <Notice role="status" tone="plain">
            Nothing else is due right now.
          </Notice>
          <Button onClick={commands.home} tone="secondary">
            Back to check-ins
          </Button>
        </>
      )}
      {question === null && !isFinished && error === '' && (
        <Notice role="status" tone="quiet">
          Opening your review…
        </Notice>
      )}
      <Question />
      <PanelFooter />
    </PanelFrame>
  );
}
