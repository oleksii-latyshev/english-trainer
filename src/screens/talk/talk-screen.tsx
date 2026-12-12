import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { useContext } from 'react';
import { evaFoldedAtom } from '@/core/eva-look';
import {
  isReviewPhase,
  isSessionBusyAtom,
  practiceStageIsWriting,
  practiceStageUsesAudio,
  type SessionDetails,
  startPracticeAtom,
} from '@/core/practice-session';
import { useSpeech } from '@/core/speech';
import { useAnswerHelpEffects } from '@/features/answer-help';
import { PlanningPause } from '@/features/planning-pause';
import {
  Composer,
  FlowMenu,
  FoldEvaButton,
  FoldedEva,
  LiveTranscript,
  TurnStage,
  useComposerEffects,
} from '@/features/talk-composer';
import { Dialogue } from '@/features/talk-dialogue';
import { PhraseHint, PhrasePins } from '@/features/talk-phrases';
import {
  NoSession,
  RolePlayBrief,
  SessionHeader,
  useSessionClock,
  useSessionState,
} from '@/features/talk-session';
import { OriginalQuestion } from '@/features/write-speak';
import { DialogueExtras } from './components/dialogue-extras';
import { ReviewStage } from './components/review-stage';
import { TalkNotices } from './components/talk-notices';
import { entranceClass } from './helpers/entrance';
import { useComposerSlots } from './model/use-composer-slots';
import { useEntrance } from './model/use-entrance';
import { type TalkGuards, useTalkGuards } from './model/use-talk-guards';
import type { TalkScreenProps } from './types';

type ContentProps = TalkScreenProps & { guards: TalkGuards; isEntering: boolean };

type WorkspaceProps = ContentProps & {
  session: SessionDetails;
  isFinishing: boolean;
  isReplying: boolean;
};

function isSpokenReplay(session: SessionDetails): boolean {
  return session.practiceMode === 'write_then_speak' && session.practicePhase === 'speaking';
}

function Workspace({
  session,
  isFinishing,
  isReplying,
  guards,
  isEntering,
  ...props
}: WorkspaceProps) {
  const slots = useComposerSlots(session, guards);
  const isReplay = isSpokenReplay(session);
  const isWriting = practiceStageIsWriting(session);
  const isEvaFolded = useAtomValue(evaFoldedAtom) && !isWriting;
  const isReplayComplete = isReplay && session.spokenTurnCount >= session.writtenTurnCount;
  return (
    <section
      aria-label="Talk workspace"
      className="mx-auto flex h-full min-h-0 w-full max-w-6xl flex-col gap-3 overflow-y-auto"
    >
      <div className={entranceClass(isEntering, 'session')}>
        <SessionHeader
          isFinishBlocked={guards.isRecalling}
          isFinishing={isFinishing}
          leading={isEvaFolded && <FoldedEva />}
          session={session}
        >
          {!isWriting && !isEvaFolded && <FoldEvaButton />}
          <FlowMenu />
        </SessionHeader>
      </div>
      {session.rolePlay && (
        <div className={entranceClass(isEntering, 'session')}>
          <RolePlayBrief brief={session.rolePlay} />
        </div>
      )}
      {isReplay && (
        <OriginalQuestion
          isComplete={isReplayComplete}
          question={session.question}
          spokenTurnCount={session.spokenTurnCount}
          writtenTurnCount={session.writtenTurnCount}
        />
      )}
      <div className={`pointer-events-none relative z-10 ${entranceClass(isEntering, 'eva')}`}>
        <TurnStage isWriting={isWriting} mood={{ isHelpOpen: guards.isHelpOpen }} />
      </div>
      <div
        className={`flex min-h-56 w-full flex-1 flex-col ${isWriting || isEvaFolded ? '' : '-mt-24'} ${entranceClass(isEntering, 'message')}`}
      >
        <Dialogue
          canReplay={practiceStageUsesAudio(session)}
          currentQuestion={isReplayComplete ? undefined : session.question}
          hasStageAbove={!isEvaFolded}
        >
          <TalkNotices />
          <PhraseHint phrase={isReplying ? null : session.phraseHint} />
          <LiveTranscript />
          <DialogueExtras guards={guards} session={session} />
        </Dialogue>
      </div>
      <div className={`shrink-0 ${entranceClass(isEntering, 'composer')}`}>
        <PlanningPause />
        <PhrasePins hint={session.phraseHint} phrases={session.phrases} />
        <Composer
          helpSlot={
            slots.helpBar && (
              <div className={entranceClass(isEntering, 'help')}>{slots.helpBar}</div>
            )
          }
          lockedReason={guards.lockedReason}
          onChooseMicrophone={props.onChooseMicrophone}
          onOpenSettings={props.onOpenSettings}
          rescueSlot={slots.rescueControl}
        />
      </div>
    </section>
  );
}

function Content(props: ContentProps) {
  const registry = useContext(RegistryContext);
  const { state } = useSessionState();
  const isBusy = useAtomValue(isSessionBusyAtom);
  if (state.tag !== 'active' && state.tag !== 'waiting' && state.tag !== 'finishing') {
    return (
      <NoSession isDisabled={isBusy} onStart={() => registry.set(startPracticeAtom, undefined)} />
    );
  }
  if (isReviewPhase(state)) return <ReviewStage guards={props.guards} session={state} />;
  return (
    <Workspace
      {...props}
      isFinishing={state.tag === 'finishing'}
      isReplying={state.tag === 'waiting'}
      session={state}
    />
  );
}

export function TalkScreen(props: TalkScreenProps) {
  useSpeech();
  useSessionClock();
  useComposerEffects();
  useAnswerHelpEffects();
  const guards = useTalkGuards();
  const isEntering = useEntrance();
  return (
    <div className="h-full min-h-0">
      <Content {...props} guards={guards} isEntering={isEntering} />
    </div>
  );
}
