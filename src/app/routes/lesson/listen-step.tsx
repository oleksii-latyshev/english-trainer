import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { isSessionBusyAtom, isSessionOpenAtom } from '@/core/practice-session';
import { ListenNotReady, ListenRun, modelAnswerAtom } from '@/features/model-answer';
import { micBlockedReason } from '../mistakes/mic-blocked-reason';

type Props = { isBusy: boolean; onDone: () => void; onSkip: () => void };

export function ListenStep({ isBusy, onDone, onSkip }: Props) {
  const loaded = useAtomValue(modelAnswerAtom);
  const isAudioBusy = useAtomValue(isSessionBusyAtom);
  const isSessionOpen = useAtomValue(isSessionOpenAtom);
  const value = AsyncResult.value(loaded);
  const answer = Option.isSome(value) ? value.value : null;
  if (answer === null && AsyncResult.isWaiting(loaded)) {
    return (
      <p className="text-caption text-muted m-0 text-center" role="status">
        Looking for Eva’s example…
      </p>
    );
  }
  if (answer === null || answer.status !== 'ready') {
    return <ListenNotReady answer={answer} isBusy={isBusy} onNext={onSkip} />;
  }
  return (
    <ListenRun
      answer={answer}
      micBlockedReason={micBlockedReason({ isSessionOpen, isAudioBusy })}
      onDone={onDone}
    />
  );
}
