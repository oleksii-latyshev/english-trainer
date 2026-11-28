import { useAtomMount, useAtomValue } from '@effect/atom-react';
import { Button } from '@/shared/ui/button';
import { Notice } from '@/shared/ui/notice';
import { phaseAtom } from '../../model/atoms';
import { drillGuardAtom } from '../../model/drill';
import { RetellResult } from '../retell-result';
import { RetellRun } from '../retell-run';
import { RetellStart } from '../retell-start';

type Props = {
  micBlockedReason: string | null;
  onOpenDebrief: (sessionId: number) => void;
  onLeave: () => void;
};

export function RetellDrill({ micBlockedReason, onOpenDebrief, onLeave }: Props) {
  useAtomMount(drillGuardAtom);
  const phase = useAtomValue(phaseAtom);
  switch (phase.tag) {
    case 'idle':
      return <RetellStart blockedReason={micBlockedReason} />;
    case 'done':
      return (
        <RetellResult onLeave={onLeave} onOpenDebrief={onOpenDebrief} outcome={phase.outcome} />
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
