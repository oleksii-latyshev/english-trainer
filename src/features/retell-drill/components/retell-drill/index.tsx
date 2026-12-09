import { useAtomMount, useAtomValue } from '@effect/atom-react';
import { useEffect, useRef } from 'react';
import { Button } from '@/shared/ui/button';
import { Notice } from '@/shared/ui/notice';
import { lastPace } from '../../helpers/last-pace';
import { phaseAtom } from '../../model/atoms';
import { drillGuardAtom } from '../../model/drill';
import type { RetellFinished, RetellLesson } from '../../types';
import { RetellResult } from '../retell-result';
import { RetellRun } from '../retell-run';
import { RetellStart } from '../retell-start';

type Props = {
  micBlockedReason: string | null;
  lesson?: RetellLesson;
  onFinished?: (finished: RetellFinished) => void;
  onOpenDebrief: (sessionId: number) => void;
  onLeave: () => void;
};

export function RetellDrill({
  micBlockedReason,
  lesson,
  onFinished,
  onOpenDebrief,
  onLeave,
}: Props) {
  useAtomMount(drillGuardAtom);
  const phase = useAtomValue(phaseAtom);
  const reportFinished = useRef(onFinished);
  reportFinished.current = onFinished;
  useEffect(() => {
    if (phase.tag === 'done') {
      reportFinished.current?.({
        sessionId: phase.outcome.session_id,
        wordsPerMinute: lastPace(phase.outcome),
      });
    }
  }, [phase]);
  switch (phase.tag) {
    case 'idle':
      return <RetellStart blockedReason={micBlockedReason} lesson={lesson} />;
    case 'done':
      return (
        <RetellResult
          isLesson={lesson !== undefined}
          onLeave={onLeave}
          onOpenDebrief={onOpenDebrief}
          outcome={phase.outcome}
        />
      );
    case 'failed':
      return (
        <Notice className="rounded-control flex items-center gap-3 border" role="alert" tone="warn">
          <span className="flex-1">{phase.message}</span>
          <Button onClick={onLeave} size="sm" tone="secondary">
            Back to Talk
          </Button>
        </Notice>
      );
    default:
      return <RetellRun phase={phase} />;
  }
}
