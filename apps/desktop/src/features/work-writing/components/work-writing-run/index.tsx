import { RegistryContext, useAtomMount, useAtomSet, useAtomValue } from '@effect/atom-react';
import { useContext } from 'react';
import type { WorkKind } from '@/core/ipc';
import type { EvaMood } from '@/shared/ui/eva';
import { kindName } from '../../helpers/kinds';
import { bubbleLine, headLine, runTitle, stepOf } from '../../helpers/run-copy';
import { stageAtom } from '../../model/atoms';
import { cancelCheck, leaveToPick, openSituationAtom, startSaying } from '../../model/run';
import { spokenEffectsAtom, spokenGuardAtom } from '../../model/spoken';
import type { DayPhrase, RunStage } from '../../types';
import { CheckingStep } from '../checking-step';
import { DoneStep } from '../done-step';
import { EvaLine } from '../eva-line';
import { FeedbackStep } from '../feedback-step';
import { KindPicker } from '../kind-picker';
import { RunHeader } from '../run-header';
import { SayStep } from '../say-step';
import { WriteStep } from '../write-step';

type Props = {
  micBlockedReason: string | null;
  onLeave: () => void;
  phrases?: readonly DayPhrase[];
  onDone?: () => void;
};

const NO_PHRASES: readonly DayPhrase[] = [];

const MOODS: Record<RunStage['tag'], EvaMood> = {
  pick: 'curious',
  loading: 'curious',
  write: 'encouraging',
  checking: 'thinking',
  feedback: 'encouraging',
  say: 'listening',
  done: 'happy',
};

export function WorkWritingRun({ micBlockedReason, onLeave, phrases = NO_PHRASES, onDone }: Props) {
  useAtomMount(spokenEffectsAtom);
  useAtomMount(spokenGuardAtom);
  const registry = useContext(RegistryContext);
  const stage = useAtomValue(stageAtom);
  const open = useAtomSet(openSituationAtom);
  const kind: WorkKind | null = stage.tag === 'pick' ? null : stage.kind;
  function another() {
    if (kind !== null && stage.tag !== 'pick') open({ kind, offset: stage.offset + 1 });
  }
  const isInLesson = onDone !== undefined;
  return (
    <div className="mx-auto flex w-full max-w-3xl flex-col items-center gap-5">
      <RunHeader
        hasKind={kind !== null}
        isDone={stage.tag === 'done'}
        line={headLine(stage, kind === null ? '' : kindName(kind), isInLesson)}
        onBack={() => (kind === null ? onLeave() : leaveToPick(registry))}
        step={stepOf(stage)}
        title={runTitle(isInLesson)}
      />
      <EvaLine line={bubbleLine(stage)} mood={MOODS[stage.tag]} />
      {(stage.tag === 'pick' || stage.tag === 'loading') && (
        <KindPicker
          isDisabled={stage.tag === 'loading'}
          onPick={(picked) => open({ kind: picked, offset: 0 })}
        />
      )}
      {stage.tag === 'write' && (
        <WriteStep onAnother={another} phrases={phrases} situation={stage.situation} />
      )}
      {stage.tag === 'checking' && (
        <CheckingStep draft={stage.draft} onCancel={() => cancelCheck(registry)} />
      )}
      {stage.tag === 'feedback' && (
        <FeedbackStep
          feedback={stage.feedback}
          onAnother={another}
          onSay={() => startSaying(registry)}
        />
      )}
      {stage.tag === 'say' && (
        <SayStep
          blockedReason={micBlockedReason}
          index={stage.index}
          key={stage.index}
          part={stage.feedback.parts[stage.index] ?? ''}
          step={stage.step}
          total={stage.feedback.parts.length}
        />
      )}
      {stage.tag === 'done' && (
        <DoneStep
          feedback={stage.feedback}
          onAnother={another}
          onDone={() => leaveToPick(registry)}
          onNext={onDone}
          results={stage.results}
        />
      )}
    </div>
  );
}
