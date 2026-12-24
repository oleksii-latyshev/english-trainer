import { useAtomValue } from '@effect/atom-react';
import { useNavigate } from '@tanstack/react-router';
import { micBlockedReason } from '@/app/routes/mistakes/mic-blocked-reason';
import { isSessionBusyAtom, isSessionOpenAtom } from '@/core/practice-session';
import { WriteForWorkScreen } from '@/screens/write-for-work';

export function WriteForWorkRoute() {
  const navigate = useNavigate();
  const isBusy = useAtomValue(isSessionBusyAtom);
  const isSessionOpen = useAtomValue(isSessionOpenAtom);
  return (
    <WriteForWorkScreen
      micBlockedReason={micBlockedReason({ isSessionOpen, isAudioBusy: isBusy })}
      onLeave={() => void navigate({ to: '/' })}
    />
  );
}
