import { useAtomValue } from '@effect/atom-react';
import { isSessionBusyAtom, isSessionOpenAtom } from '@/core/practice-session';
import { PhrasesRun } from '@/features/phrase-drill';
import { micBlockedReason } from '../mistakes/mic-blocked-reason';

type Props = { onDone: () => void };

export function PhrasesStep({ onDone }: Props) {
  const isBusy = useAtomValue(isSessionBusyAtom);
  const isSessionOpen = useAtomValue(isSessionOpenAtom);
  return (
    <div className="mx-auto flex w-full max-w-270 flex-col gap-6">
      <PhrasesRun
        micBlockedReason={micBlockedReason({ isSessionOpen, isAudioBusy: isBusy })}
        onDone={onDone}
      />
    </div>
  );
}
