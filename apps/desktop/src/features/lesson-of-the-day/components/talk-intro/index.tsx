import { Mic } from 'lucide-react';
import { Button } from '@/shared/ui/button';
import { CountdownRing } from '@/shared/ui/countdown-ring';
import { ListGroup, ListRow } from '@/shared/ui/list-group';
import { clock } from '../../helpers/lesson-copy';
import { clockLabel, PLAN_SECONDS } from '../../helpers/plan-clock';
import { usePlanCountdown } from '../../model/use-plan-countdown';
import type { PlanPhrase } from '../../types';

type Props = {
  summary: string;
  phrases: readonly PlanPhrase[];
  hasOpenConversation: boolean;
  isFixSkipped: boolean;
  isDisabled: boolean;
  error: string;
  onTalk: () => void;
};

function PhraseList({ phrases }: { phrases: readonly PlanPhrase[] }) {
  return (
    <section aria-label="Phrases of the day" className="flex w-full flex-col gap-2 text-left">
      <p className="text-caption text-muted m-0">
        Try to use these while you talk. They tick when you say them.
      </p>
      <ListGroup>
        {phrases.map((phrase) => (
          <ListRow
            key={phrase.phrase}
            subtitle={
              <>
                {phrase.meaning}
                {phrase.example && (
                  <span className="text-foreground mt-1 block">“{phrase.example}”</span>
                )}
              </>
            }
            title={phrase.phrase}
          />
        ))}
      </ListGroup>
    </section>
  );
}

export function TalkIntro({
  summary,
  phrases,
  hasOpenConversation,
  isFixSkipped,
  isDisabled,
  error,
  onTalk,
}: Props) {
  const isPlanning = !hasOpenConversation && !isDisabled && !error;
  const seconds = usePlanCountdown(isPlanning, onTalk);
  return (
    <section aria-label="Talk step" className="flex w-full max-w-130 flex-col items-center gap-4">
      <div className="flex w-full items-center justify-between gap-4 text-left">
        <div className="flex flex-col gap-1">
          <h2 className="m-0 text-2xl font-bold">
            {hasOpenConversation ? 'Talk to Eva' : 'Plan your talk'}
          </h2>
          <p className="text-muted leading-copy m-0">
            {summary}. Your Debrief and Lock it in come right after.
          </p>
        </div>
        {isPlanning && (
          <CountdownRing
            label={clockLabel(seconds)}
            max={PLAN_SECONDS}
            text={clock(seconds)}
            value={seconds}
          />
        )}
      </div>
      {phrases.length > 0 && <PhraseList phrases={phrases} />}
      <div className="flex w-full items-center justify-between gap-3">
        <span className="text-caption text-faint">
          {isPlanning && 'At 0:00 Talk opens on its own.'}
        </span>
        <Button disabled={isDisabled} onClick={onTalk} tone="primary">
          <Mic aria-hidden="true" />
          {hasOpenConversation ? 'Continue' : 'Start now'}
        </Button>
      </div>
      {error && (
        <p className="text-caption text-warn-text m-0" role="alert">
          {error}
        </p>
      )}
      {isFixSkipped && (
        <p className="text-caption text-faint m-0">
          Nothing from earlier days needs fixing, so the lesson starts here.
        </p>
      )}
    </section>
  );
}
