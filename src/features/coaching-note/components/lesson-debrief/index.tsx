import { useAtom, useAtomMount, useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import type { ReactNode } from 'react';
import { lockInOfferAtom } from '@/core/mistakes';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import { Eva } from '@/shared/ui/eva';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { MarkedRewrite } from '@/shared/ui/marked-rewrite';
import { debriefCards } from '../../helpers/debrief-cards';
import { uncheckedCopy } from '../../helpers/failure-copy';
import {
  checkingCount,
  fixesHeading,
  fixesStatus,
  isLockInNext,
  MAIN_FIX_COUNT,
  type MainFix,
  mainFixes,
  reasonLabel,
} from '../../helpers/main-fixes';
import {
  conversationAtom,
  conversationUpdatesAtom,
  lessonDebriefShowsAllAtom,
} from '../../model/atoms';
import type { LockInOffer, ReviewedConversation } from '../../types';
import { Debrief } from '../debrief';
import { FailureLine } from '../failure-line';

type Props = Parameters<typeof Debrief>[0] & { onNext: () => void; phrasesUsed?: ReactNode };

function FixCard({ fix, number }: { fix: MainFix; number: number }) {
  return (
    <li>
      <GlassPanel aria-label={`Fix ${number}`} className="flex gap-3 rounded-2xl px-4 py-3.5">
        <span className="bg-accent-soft text-foreground flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-bold">
          {number}
        </span>
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          {(fix.rule_title || fix.reason) && (
            <span className="text-caption text-faint flex flex-wrap items-center gap-2 font-semibold">
              {fix.rule_title}
              {fix.reason && <Chip tone="warning">{reasonLabel(fix.reason)}</Chip>}
            </span>
          )}
          <s className="text-caption text-muted" data-word-lookup>
            {fix.said}
          </s>
          <MarkedRewrite rewrite={fix.corrected} transcript={fix.said} />
          {fix.explanation && (
            <p className="text-caption text-muted leading-copy m-0" data-word-lookup>
              {fix.explanation}
            </p>
          )}
        </div>
      </GlassPanel>
    </li>
  );
}

function placeholderNumbers(after: number, count: number): readonly number[] {
  return Array.from({ length: count }, (_, index) => after + index + 1);
}

function Placeholder({ number }: { number: number }) {
  return (
    <li aria-hidden="true">
      <GlassPanel className="flex gap-3 rounded-2xl px-4 py-3.5">
        <span className="bg-surface-2 text-faint flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-bold">
          {number}
        </span>
        <span className="flex flex-1 flex-col gap-2 pt-1">
          <span className="bg-surface-2 h-3 w-1/3 rounded-md" />
          <span className="bg-surface-2 h-3 w-4/5 rounded-md" />
          <span className="bg-surface-2 h-3 w-3/5 rounded-md" />
        </span>
      </GlassPanel>
    </li>
  );
}

function Footer({
  offer,
  answerCount,
  onShowAll,
  onNext,
}: {
  offer: LockInOffer | null;
  answerCount: number;
  onShowAll: () => void;
  onNext: () => void;
}) {
  return (
    <div className="flex items-center justify-between gap-3">
      <Button onClick={onShowAll} tone="quiet">
        All answers ({answerCount})
      </Button>
      <Button onClick={onNext} tone="primary">
        {isLockInNext(offer) ? 'Lock it in' : 'Next'}
      </Button>
    </div>
  );
}

function Fixes({
  conversation,
  offer,
  phrasesUsed,
  onShowAll,
  onNext,
}: {
  conversation: ReviewedConversation;
  offer: LockInOffer | null;
  phrasesUsed: ReactNode;
  onShowAll: () => void;
  onNext: () => void;
}) {
  const fixes = mainFixes(offer);
  const answerCount = debriefCards(conversation).length;
  const checking = checkingCount(conversation);
  const unchecked = uncheckedCopy(conversation.coaching);
  const isChecking = checking > 0;
  const placeholders = isChecking ? MAIN_FIX_COUNT - fixes.length : 0;
  const isEmpty = fixes.length === 0 && !isChecking;
  return (
    <section aria-label="Lesson Debrief" className="flex flex-col gap-4">
      {isEmpty && (
        <div className="flex justify-center">
          <Eva decorative mood="happy" size={96} />
        </div>
      )}
      <div className={`flex flex-col gap-0.5 ${isEmpty ? 'items-center text-center' : ''}`}>
        <h2 className="m-0 text-2xl font-bold">
          {fixesHeading(fixes.length, isChecking, unchecked !== null)}
        </h2>
        <p className="text-caption text-muted m-0" role="status">
          {isEmpty && !unchecked
            ? 'Every checked answer was fine. Your upgrades and words are in All answers.'
            : fixesStatus(answerCount, checking, isLockInNext(offer))}
        </p>
      </div>
      {(fixes.length > 0 || placeholders > 0) && (
        <ol aria-label="Main fixes" className="m-0 flex list-none flex-col gap-2.5 p-0">
          {fixes.map((fix, index) => (
            <FixCard fix={fix} key={fix.mistake_id} number={index + 1} />
          ))}
          {placeholderNumbers(fixes.length, placeholders).map((number) => (
            <Placeholder key={number} number={number} />
          ))}
        </ol>
      )}
      {unchecked && (
        <p className="text-caption text-muted leading-copy m-0" role="status">
          <FailureLine copy={unchecked} />
        </p>
      )}
      {phrasesUsed}
      <Footer answerCount={answerCount} offer={offer} onNext={onNext} onShowAll={onShowAll} />
    </section>
  );
}

function AllAnswers({
  onBack,
  onNext: _onNext,
  phrasesUsed: _phrasesUsed,
  ...props
}: Props & { onBack: () => void }) {
  return (
    <div className="flex flex-col gap-4">
      <div>
        <Button onClick={onBack} tone="quiet">
          ← Three fixes
        </Button>
      </div>
      <Debrief {...props} />
    </div>
  );
}

export function LessonDebrief(props: Props) {
  const { sessionId, onNext, phrasesUsed } = props;
  useAtomMount(conversationUpdatesAtom(sessionId));
  const [showsAll, setShowsAll] = useAtom(lessonDebriefShowsAllAtom(sessionId));
  const conversation = AsyncResult.value(useAtomValue(conversationAtom(sessionId)));
  const offer = Option.getOrNull(AsyncResult.value(useAtomValue(lockInOfferAtom(sessionId))));
  if (showsAll) return <AllAnswers {...props} onBack={() => setShowsAll(false)} />;
  if (Option.isNone(conversation)) {
    const { onNext: _onNext, phrasesUsed: _phrasesUsed, ...debrief } = props;
    return <Debrief {...debrief} />;
  }
  return (
    <Fixes
      conversation={conversation.value}
      offer={offer}
      onNext={onNext}
      onShowAll={() => setShowsAll(true)}
      phrasesUsed={phrasesUsed}
    />
  );
}
