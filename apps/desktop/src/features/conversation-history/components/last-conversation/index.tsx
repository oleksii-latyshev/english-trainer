import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { Button } from '@/shared/ui/button';
import { dayName } from '../../helpers/day-name';
import { recentConversationsAtom } from '../../model/atoms';

type Props = {
  onOpen: (sessionId: number) => void;
  onSeeAll: () => void;
};

export function LastConversation({ onOpen, onSeeAll }: Props) {
  const page = Option.getOrNull(AsyncResult.value(useAtomValue(recentConversationsAtom)));
  const last = page?.sessions[0];
  if (last === undefined) return null;
  return (
    <div className="text-caption text-muted flex flex-wrap items-center justify-center gap-x-1.5">
      <span>
        Last: {dayName(last.ended_at)} · {last.title} ·
      </span>
      <Button onClick={() => onOpen(last.session_id)} size="sm" tone="ghost">
        Open its Debrief
      </Button>
      <Button onClick={onSeeAll} size="sm" tone="ghost">
        See all
      </Button>
    </div>
  );
}
