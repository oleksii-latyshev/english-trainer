import { useAtomValue } from '@effect/atom-react';
import { useNavigate } from '@tanstack/react-router';
import { micBlockedReason } from '@/app/routes/mistakes/mic-blocked-reason';
import { isSessionBusyAtom, isSessionOpenAtom } from '@/core/practice-session';
import { RetellScreen } from '@/screens/retell';

export function RetellRoute() {
  const navigate = useNavigate();
  const isBusy = useAtomValue(isSessionBusyAtom);
  const isSessionOpen = useAtomValue(isSessionOpenAtom);
  return (
    <RetellScreen
      micBlockedReason={micBlockedReason({ isSessionOpen, isAudioBusy: isBusy })}
      onLeave={() => void navigate({ to: '/' })}
      onOpenDebrief={(sessionId) =>
        void navigate({ to: '/conversations/$sessionId', params: { sessionId: String(sessionId) } })
      }
    />
  );
}
