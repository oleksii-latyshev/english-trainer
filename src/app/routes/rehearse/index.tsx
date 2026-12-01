import { useAtomValue } from '@effect/atom-react';
import { Navigate, useParams, useRouter } from '@tanstack/react-router';
import { isSessionBusyAtom, isSessionOpenAtom } from '@/core/practice-session';
import { RehearseScreen } from '@/screens/rehearse';
import { micBlockedReason } from '../mistakes/mic-blocked-reason';

export function rehearseLocation(sessionId?: number) {
  if (sessionId === undefined) return { to: '/rehearse' } as const;
  return { to: '/rehearse/$sessionId', params: { sessionId: String(sessionId) } } as const;
}

export function RehearseRoute() {
  const router = useRouter();
  const { sessionId } = useParams({ strict: false });
  const isBusy = useAtomValue(isSessionBusyAtom);
  const isSessionOpen = useAtomValue(isSessionOpenAtom);
  const id = sessionId === undefined ? null : Number(sessionId);
  if (id !== null && (!Number.isInteger(id) || id <= 0)) return <Navigate replace to="/" />;
  return (
    <RehearseScreen
      micBlockedReason={micBlockedReason({ isSessionOpen, isAudioBusy: isBusy })}
      onLeave={() => router.history.back()}
      sessionId={id}
    />
  );
}
