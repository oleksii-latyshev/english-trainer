import { useAtomValue } from '@effect/atom-react';
import { useNavigate } from '@tanstack/react-router';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { useEffect, useState } from 'react';
import { lockInOfferAtom } from '@/core/mistakes';
import { isSessionBusyAtom, isSessionOpenAtom } from '@/core/practice-session';
import { LockInNotice } from '@/features/lesson-of-the-day';
import { type FinishedSession, useLiveWrapup, wrapupAtom } from '@/features/wrap-up';
import { LockInScreen } from '@/screens/lock-in';
import { micBlockedReason } from '../mistakes/mic-blocked-reason';
import { rehearseLocation } from '../rehearse';

type Props = {
  sessionId: number;
  onDone: () => void;
  onLeave: () => void;
};

type StepProps = Props & { isReviewing: boolean };

function isStillReviewing(summary: FinishedSession): boolean {
  return summary.pending_coaching > 0 && !summary.is_coaching_paused;
}

function LockInContent({ sessionId, onDone, onLeave, isReviewing }: StepProps) {
  const navigate = useNavigate();
  const isBusy = useAtomValue(isSessionBusyAtom);
  const isSessionOpen = useAtomValue(isSessionOpenAtom);
  const offerResult = useAtomValue(lockInOfferAtom(sessionId));
  const hasOffer = Option.getOrNull(AsyncResult.value(offerResult)) !== null;
  const [wasOffered, setWasOffered] = useState(false);

  useEffect(() => {
    if (hasOffer) setWasOffered(true);
  }, [hasOffer]);

  if (hasOffer || wasOffered) {
    return (
      <LockInScreen
        micBlockedReason={micBlockedReason({ isSessionOpen, isAudioBusy: isBusy })}
        onDone={onDone}
        onLeave={onLeave}
        onRehearse={(id) => {
          onDone();
          void navigate(rehearseLocation(id));
        }}
        sessionId={sessionId}
      />
    );
  }
  if (AsyncResult.isInitial(offerResult) || isReviewing) return <LockInNotice kind="waiting" />;
  return <LockInNotice kind="empty" onNext={onDone} />;
}

function LiveLockIn({ initial, ...props }: Props & { initial: FinishedSession }) {
  const summary = useLiveWrapup(initial);
  return <LockInContent {...props} isReviewing={isStillReviewing(summary)} />;
}

export function LockInStep(props: Props) {
  const summary = AsyncResult.value(useAtomValue(wrapupAtom(props.sessionId)));
  if (Option.isNone(summary)) return <LockInNotice kind="waiting" />;
  return <LiveLockIn {...props} initial={summary.value} />;
}
