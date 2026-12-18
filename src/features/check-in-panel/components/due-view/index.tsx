import { useAtomMount, useAtomValue } from '@effect/atom-react';
import { Check } from 'lucide-react';
import { Button } from '@/shared/ui/button';
import { GlassInset } from '@/shared/ui/glass-inset';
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
import { CardActions } from '../check-in-card/actions';
import { AnswerControls } from '../check-in-card/answer-controls';
import { CardFrame } from '../check-in-card/card-frame';
import { Cue } from '../check-in-card/cue';
import { CardAlert, CardNote } from '../check-in-card/note';

function Result() {
  const commands = usePanelCommands();
  const result = useAtomValue(dueResultAtom);
  const hasMore = useAtomValue(dueRemainingAtom);
  if (result === null) return null;
  const isRemembered = result.saved_response === 'remembered';
  return (
    <>
      <p className="text-cue m-0 flex items-center gap-2 font-semibold">
        {isRemembered ? (
          <Check aria-hidden="true" className="text-ok-text size-5 flex-none" />
        ) : (
          <span aria-hidden="true" className="bg-warn size-2.5 flex-none rounded-full" />
        )}
        {isRemembered ? 'Remembered' : 'Not yet'}
      </p>
      <section aria-label="You said" className="flex flex-col gap-0.5">
        <h2 className="text-faint m-0 text-xs font-semibold">You said</h2>
        <p className="text-control text-muted m-0 wrap-anywhere">{result.transcript}</p>
      </section>
      <GlassInset>
        <p className="text-control m-0">It was: {result.target}</p>
        <p className="text-faint m-0 text-xs">{nextReviewLine(result.interval_days)}</p>
      </GlassInset>
      <CardActions>
        {hasMore && (
          <Button className="flex-1" onClick={commands.nextDue} tone="primary">
            Next one
          </Button>
        )}
        <Button className="flex-1" onClick={commands.home} tone={hasMore ? 'secondary' : 'primary'}>
          {hasMore ? 'Enough for now' : 'Done'}
        </Button>
      </CardActions>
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
      <CardNote>{`${position} of ${Math.max(total, position)} · answer aloud`}</CardNote>
      <Cue text={question.cue} />
      {result === null ? (
        <AnswerControls startLabel="Say it" stopLabel="Done" untilStopped />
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
    <CardFrame kind="Remember the phrase">
      {error !== '' && <CardAlert>{error}</CardAlert>}
      {question === null && isFinished && (
        <>
          <CardNote>Nothing else is due right now.</CardNote>
          <CardActions>
            <Button className="flex-1" onClick={commands.home} tone="primary">
              Done
            </Button>
          </CardActions>
        </>
      )}
      {question === null && !isFinished && error === '' && (
        <CardNote>Opening your review…</CardNote>
      )}
      <Question />
    </CardFrame>
  );
}
