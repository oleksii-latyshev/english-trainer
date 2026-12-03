import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { lockInOfferAtom } from '@/core/mistakes';
import { Button } from '@/shared/ui/button';
import { dayName } from '../../helpers/day-name';
import { lockInLabel } from '../../helpers/lock-in-label';
import { recentConversationsAtom } from '../../model/atoms';

type Props = { onOpen: (sessionId: number) => void };

type OfferProps = Props & { sessionId: number; endedAt: number };

function OpenOffer({ sessionId, endedAt, onOpen }: OfferProps) {
  const offer = Option.getOrNull(AsyncResult.value(useAtomValue(lockInOfferAtom(sessionId))));
  if (offer === null || offer.phase === 'done' || offer.mistakes.length === 0) return null;
  return (
    <Button onClick={() => onOpen(sessionId)} size="sm" tone="quiet">
      {lockInLabel(offer.mistakes.length, dayName(endedAt), offer.minutes)}
    </Button>
  );
}

export function LockInPill({ onOpen }: Props) {
  const page = Option.getOrNull(AsyncResult.value(useAtomValue(recentConversationsAtom)));
  const last = page?.sessions[0];
  if (last === undefined) return null;
  return <OpenOffer endedAt={last.ended_at} onOpen={onOpen} sessionId={last.session_id} />;
}
