import { useAtomValue } from '@effect/atom-react';
import { Navigate, useNavigate, useParams, useRouter } from '@tanstack/react-router';
import { isSessionBusyAtom, isSessionOpenAtom } from '@/core/practice-session';
import { LockInScreen } from '@/screens/lock-in';
import { micBlockedReason } from '../mistakes/mic-blocked-reason';
import { rehearseLocation } from '../rehearse';

export function LockInRoute() {
  const router = useRouter();
  const navigate = useNavigate();
  const { sessionId } = useParams({ from: '/lock-in/$sessionId' });
  const isBusy = useAtomValue(isSessionBusyAtom);
  const isSessionOpen = useAtomValue(isSessionOpenAtom);
  const id = Number(sessionId);
  if (!Number.isInteger(id) || id <= 0) return <Navigate replace to="/" />;
  return (
    <LockInScreen
      micBlockedReason={micBlockedReason({ isSessionOpen, isAudioBusy: isBusy })}
      onLeave={() => router.history.back()}
      onRehearse={(rehearseSessionId) =>
        void navigate({ ...rehearseLocation(rehearseSessionId), replace: true })
      }
      sessionId={id}
    />
  );
}
