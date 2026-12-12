import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { todayPhrasesAtom } from '@/core/phrase-drill';
import { isSessionBusyAtom, isSessionOpenAtom } from '@/core/practice-session';
import { type DayPhrase, WorkWritingRun } from '@/features/work-writing';
import { micBlockedReason } from '../mistakes/mic-blocked-reason';

type Props = { onDone: () => void; onLeave: () => void };

export function WriteStep({ onDone, onLeave }: Props) {
  const isAudioBusy = useAtomValue(isSessionBusyAtom);
  const isSessionOpen = useAtomValue(isSessionOpenAtom);
  const today = AsyncResult.value(useAtomValue(todayPhrasesAtom));
  const phrases: readonly DayPhrase[] = Option.isSome(today)
    ? today.value.map(({ phrase, forms }) => ({ phrase, forms }))
    : [];
  return (
    <WorkWritingRun
      micBlockedReason={micBlockedReason({ isSessionOpen, isAudioBusy })}
      onDone={onDone}
      onLeave={onLeave}
      phrases={phrases}
    />
  );
}
