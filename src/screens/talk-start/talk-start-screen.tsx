import { useAtom } from '@effect/atom-react';
import { useEffect, useId, useState } from 'react';
import { ClaudeLoginNotice } from '@/features/claude-login';
import { LastConversation, LockInPill } from '@/features/conversation-history';
import { LessonCard } from '@/features/lesson-of-the-day';
import { type InterviewKind, MockInterviewCard } from '@/features/mock-interview';
import { DrillCard } from '@/features/phrase-drill';
import {
  ChangePanel,
  canStart,
  leavingClass,
  type PracticeSelection,
  practiceSelectionAtom,
  SelectionLine,
  StartError,
  StartGreeting,
  TalkButton,
  toPracticeOptions,
} from '@/features/practice-setup';
import { RetellCard } from '@/features/retell-drill';
import { canOfferWarmup, startsWithWarmup, WarmupLine } from '@/features/review-warmup';
import { RolePlayCard, type RolePlayKind } from '@/features/role-play';
import { ResumeCard } from '@/features/session-resume';
import { WorkWritingCard } from '@/features/work-writing';
import type { TalkStartScreenProps } from './types';

const OTHER_PRACTICE_ID = 'other-practice-heading';

export function TalkStartScreen({
  learnerName,
  status,
  error,
  openSession,
  review,
  onStart,
  onStartInterview,
  onStartRolePlay,
  onStartWarmup,
  onContinue,
  onOpenLesson,
  onOpenLockIn,
  onOpenRetell,
  onOpenWriteForWork,
  onOpenRehearse,
  onOpenConversation,
  onSeeAllConversations,
}: TalkStartScreenProps) {
  const panelId = useId();
  const [selection, setSelection] = useAtom(practiceSelectionAtom);
  const [isChanging, setIsChanging] = useState(false);
  const [warmupFirst, setWarmupFirst] = useState(false);
  const [isRequested, setIsRequested] = useState(false);
  const isIdle = status === 'ready';
  const nextPhrase = review?.nextPhrase;
  const isLeaving = isRequested && error === '';
  const isStartable = canStart(selection);

  useEffect(() => {
    if (error !== '') setIsRequested(false);
  }, [error]);

  function change(patch: Partial<PracticeSelection>) {
    setSelection((current) => ({ ...current, ...patch }));
  }

  function start(pick: 'chosen' | 'random' = 'chosen') {
    const options = toPracticeOptions(selection, pick);
    if (startsWithWarmup({ mode: selection.mode, nextPhrase, warmupFirst })) {
      onStartWarmup(options);
      return;
    }
    setIsRequested(true);
    onStart(options);
  }

  function startInterview(kind: InterviewKind) {
    setIsRequested(true);
    onStartInterview(kind);
  }

  function startRolePlay(kind: RolePlayKind) {
    setIsRequested(true);
    onStartRolePlay(kind);
  }

  const isWarmupOffered = !openSession && canOfferWarmup({ mode: selection.mode, nextPhrase });

  return (
    <div className="mx-auto flex w-full max-w-190 flex-col items-center gap-6 pb-4">
      <StartGreeting isLeaving={isLeaving} name={learnerName} />
      <ClaudeLoginNotice />
      <div className={`flex w-full flex-col items-center gap-5 ${leavingClass(isLeaving)}`}>
        {openSession ? (
          <ResumeCard
            isDisabled={status === 'restoring'}
            onContinue={onContinue}
            session={openSession}
          />
        ) : (
          <>
            <TalkButton
              canStart={isStartable}
              mode={selection.mode}
              onStart={() => start()}
              status={status}
            />
            {!isStartable && (
              <p className="text-caption text-muted m-0" role="status">
                Add a subject under Change to start.
              </p>
            )}
            <SelectionLine
              isOpen={isChanging}
              onToggle={() => setIsChanging((open) => !open)}
              panelId={panelId}
              selection={selection}
            />
            {isChanging && (
              <ChangePanel
                disabled={!isIdle}
                id={panelId}
                onChange={change}
                onRandom={() => start('random')}
                selection={selection}
              />
            )}
          </>
        )}
        {!openSession && <LessonCard onOpen={onOpenLesson} />}
        {isWarmupOffered && review && (
          <WarmupLine
            disabled={!isIdle}
            dueCount={review.dueCount}
            onWarmupFirstChange={setWarmupFirst}
            warmupFirst={warmupFirst}
          />
        )}
        <LockInPill onOpen={onOpenLockIn} />
        {error && (
          <StartError
            isRetryDisabled={!isIdle}
            message={error}
            onRetry={openSession ? undefined : () => start()}
          />
        )}
        {!openSession && (
          <section aria-labelledby={OTHER_PRACTICE_ID} className="flex w-full flex-col gap-3">
            <h2 className="text-caption text-faint m-0 font-semibold" id={OTHER_PRACTICE_ID}>
              Other practice · not a conversation
            </h2>
            <div className="grid grid-cols-[repeat(auto-fit,minmax(13rem,1fr))] gap-3 text-left">
              <RetellCard onOpen={onOpenRetell} />
              <DrillCard onOpen={onOpenRehearse} />
              <WorkWritingCard onOpen={onOpenWriteForWork} />
              <MockInterviewCard isDisabled={!isIdle} onStart={startInterview} />
              <RolePlayCard isDisabled={!isIdle} onStart={startRolePlay} />
            </div>
          </section>
        )}
        <LastConversation onOpen={onOpenConversation} onSeeAll={onSeeAllConversations} />
      </div>
    </div>
  );
}
