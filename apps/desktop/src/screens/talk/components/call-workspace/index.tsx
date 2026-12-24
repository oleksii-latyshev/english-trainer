import type { SessionDetails } from '@/core/practice-session';
import { PlanningPause } from '@/features/planning-pause';
import { CallAnswer, CallStage, useLiveCaption } from '@/features/talk-composer';
import { Captions } from '@/features/talk-dialogue';
import { PhraseHint, PhrasePins } from '@/features/talk-phrases';
import { CallHeader } from '@/features/talk-session';
import { useIsAskingWord, useWordAnswer, WordCaption, WordForm } from '@/features/word-help';
import { entranceClass } from '../../helpers/entrance';
import { useComposerSlots } from '../../model/use-composer-slots';
import type { TalkGuards } from '../../model/use-talk-guards';
import type { TalkScreenProps } from '../../types';
import { BackupNote, CallChips } from '../call-chips';
import { CallControls } from '../call-controls';
import { DialogueExtras } from '../dialogue-extras';
import { TalkNotices } from '../talk-notices';

type Props = TalkScreenProps & {
  session: SessionDetails;
  guards: TalkGuards;
  isFinishing: boolean;
  isReplying: boolean;
  isEntering: boolean;
};

export function CallWorkspace({
  session,
  guards,
  isFinishing,
  isReplying,
  isEntering,
  onOpenSettings,
  onChooseMicrophone,
}: Props) {
  const slots = useComposerSlots(session, guards);
  const liveText = useLiveCaption();
  const isAskingWord = useIsAskingWord();
  const wordAnswer = useWordAnswer();
  return (
    <section
      aria-label="Call with Eva"
      className="talk-screen flex h-full min-h-0 w-full flex-col items-center gap-2 overflow-y-auto pb-4"
    >
      <div className={`w-full ${entranceClass(isEntering, 'session')}`}>
        <CallHeader session={session}>
          <CallChips />
        </CallHeader>
      </div>
      <div className={entranceClass(isEntering, 'eva')}>
        <CallStage isHelpOpen={guards.isHelpOpen} isWaitingForWord={isAskingWord} />
      </div>
      <div
        className={`mask-fade-top-sm flex min-h-24 w-full flex-1 flex-col-reverse overflow-y-auto px-8 pt-4 ${entranceClass(isEntering, 'message')}`}
      >
        <div className="mx-auto flex w-full max-w-190 shrink-0 flex-col gap-3">
          <Captions
            correctedWords={isReplying ? null : session.correctedWords}
            currentQuestion={session.question}
            extra={wordAnswer && <WordCaption answer={wordAnswer} />}
            isThinking={isReplying}
            liveText={liveText}
          />
          <BackupNote />
          <TalkNotices />
          <PhraseHint phrase={isReplying ? null : session.phraseHint} />
          <DialogueExtras guards={guards} session={session} />
        </div>
      </div>
      <div
        className={`flex min-h-0 w-full flex-col items-center gap-2.5 overflow-y-auto px-8 py-0.5 ${entranceClass(isEntering, 'composer')}`}
      >
        <PlanningPause />
        <PhrasePins hint={session.phraseHint} phrases={session.phrases} />
        <WordForm />
        <div className={isAskingWord ? 'hidden' : 'contents'}>
          <CallAnswer
            helpSlot={
              slots.helpBar && (
                <div className={entranceClass(isEntering, 'help')}>{slots.helpBar}</div>
              )
            }
            lockedReason={guards.lockedReason}
            onChooseMicrophone={onChooseMicrophone}
            onOpenSettings={onOpenSettings}
            rescueSlot={slots.rescueControl}
          />
        </div>
      </div>
      <CallControls guards={guards} isFinishing={isFinishing} session={session} />
    </section>
  );
}
