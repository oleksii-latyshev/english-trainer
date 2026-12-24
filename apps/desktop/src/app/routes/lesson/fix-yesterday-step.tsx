import { useAtomValue } from '@effect/atom-react';
import { isSessionBusyAtom, isSessionOpenAtom } from '@/core/practice-session';
import { FixYesterdayRun } from '@/features/mistake-run';
import { micBlockedReason } from '../mistakes/mic-blocked-reason';

type Props = { onDone: () => void };

export function FixYesterdayStep({ onDone }: Props) {
  const isBusy = useAtomValue(isSessionBusyAtom);
  const isSessionOpen = useAtomValue(isSessionOpenAtom);
  return (
    <div className="mx-auto flex w-full max-w-270 flex-col gap-6">
      <FixYesterdayRun
        micBlockedReason={micBlockedReason({ isSessionOpen, isAudioBusy: isBusy })}
        onDone={onDone}
      />
    </div>
  );
}
