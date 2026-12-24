import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { lockInOfferAtom } from '@/core/mistakes';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import type { FailureCopy } from '../../helpers/failure-copy';
import { focusRuleLine } from '../../helpers/focus-rule-line';
import { habitLine } from '../../helpers/habit-line';
import { wonPhrases } from '../../helpers/win-line';
import type { DebriefWin, DebriefWord, FocusRule, Habit, RuleKey } from '../../types';
import { AnswerShapeCardBlock } from '../answer-shape-card';
import { ConnectorCardBlock } from '../connector-card';
import { CrutchCardBlock } from '../crutch-card';
import { FailureLine } from '../failure-line';
import { LockInOffer } from '../lock-in-offer';
import { SummaryWords } from '../summary-words';

type Props = {
  sessionId: number;
  words: readonly DebriefWord[];
  wins: readonly DebriefWin[];
  habits: readonly Habit[];
  focusRule: FocusRule | null;
  unchecked: FailureCopy | null;
  isStartingRun: boolean;
  onPractiseRule: (ruleKey: RuleKey) => void;
  onLockIn: (sessionId: number) => void;
  onRehearse: (sessionId: number) => void;
  isTaken: (word: DebriefWord) => boolean;
};

function Wins({ wins }: { wins: readonly DebriefWin[] }) {
  const won = wonPhrases(wins);
  if (won.length === 0) return null;
  return (
    <div className="flex flex-col gap-1">
      <h4 className="text-caption text-faint m-0 font-normal">Used on your own</h4>
      <ul className="m-0 flex list-none flex-col gap-1 p-0">
        {won.map((phrase) => (
          <li className="text-caption text-ok font-semibold wrap-anywhere" key={phrase}>
            ✓ {phrase}
          </li>
        ))}
      </ul>
    </div>
  );
}

function Habits({ habits }: { habits: readonly Habit[] }) {
  if (habits.length === 0) return null;
  return (
    <div className="flex flex-col gap-1">
      <h4 className="text-caption text-faint m-0 font-normal">Your habits</h4>
      <p className="text-caption text-muted leading-copy m-0">
        Plain words that come up in your recent conversations.
      </p>
      <ul className="m-0 flex list-none flex-col gap-1 p-0">
        {habits.map((habit) => (
          <li className="text-caption text-foreground font-semibold" key={habit.word}>
            {habitLine(habit)}
          </li>
        ))}
      </ul>
    </div>
  );
}

function FocusRuleBlock({
  focusRule,
  isStartingRun,
  onPractiseRule,
}: Pick<Props, 'isStartingRun' | 'onPractiseRule'> & { focusRule: FocusRule }) {
  return (
    <div className="flex flex-col gap-1.5">
      <h4 className="text-caption text-faint m-0 font-normal">Rule to practise</h4>
      <div className="flex flex-wrap items-baseline gap-2">
        <span className="text-body text-foreground font-semibold">{focusRule.title}</span>
        {focusRule.came_back && <Chip tone="warning">Came back</Chip>}
      </div>
      <p className="text-caption text-muted leading-copy m-0">{focusRule.summary}</p>
      <p className="text-caption text-faint m-0">{focusRuleLine(focusRule)}</p>
      <div>
        <Button
          onClick={() => onPractiseRule(focusRule.rule_key)}
          pending={isStartingRun}
          tone="secondary"
        >
          Practise this rule
        </Button>
      </div>
    </div>
  );
}

export function DebriefSummary({
  sessionId,
  words,
  wins,
  habits,
  focusRule,
  unchecked,
  isStartingRun,
  onPractiseRule,
  onLockIn,
  onRehearse,
  isTaken,
}: Props) {
  const taken = words.filter(isTaken);
  const offerResult = useAtomValue(lockInOfferAtom(sessionId));
  const offer = Option.getOrNull(AsyncResult.value(offerResult));
  const isOfferPending = AsyncResult.isInitial(offerResult);
  return (
    <section
      aria-label="Debrief summary"
      className="border-line bg-surface flex flex-col gap-3 rounded-2xl border px-4.5 py-3.5"
    >
      {unchecked && (
        <p className="text-caption text-muted leading-copy m-0" role="status">
          <FailureLine copy={unchecked} />
        </p>
      )}
      {offer ? (
        <LockInOffer
          offer={offer}
          onLockIn={onLockIn}
          onRehearse={onRehearse}
          taken={taken}
          words={words}
        />
      ) : (
        <SummaryWords isRich={false} taken={taken} title="Words you took" words={words} />
      )}
      <CrutchCardBlock sessionId={sessionId} />
      <ConnectorCardBlock sessionId={sessionId} />
      <AnswerShapeCardBlock sessionId={sessionId} />
      <Wins wins={wins} />
      <Habits habits={habits} />
      {!offer && !isOfferPending && focusRule && (
        <FocusRuleBlock
          focusRule={focusRule}
          isStartingRun={isStartingRun}
          onPractiseRule={onPractiseRule}
        />
      )}
    </section>
  );
}
