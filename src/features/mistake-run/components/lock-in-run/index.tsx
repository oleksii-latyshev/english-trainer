import { RegistryContext, useAtomMount, useAtomRefresh, useAtomValue } from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { useContext } from 'react';
import { lockInOfferAtom } from '@/core/mistakes';
import { Button } from '@/shared/ui/button';
import { Notice } from '@/shared/ui/notice';
import { lockInLoadAtom, lockInRunAtom } from '../../model/lock-in';
import { spokenEffectsAtom, spokenGuardAtom } from '../../model/spoken';
import { LockInHeader } from '../lock-in-header';
import { LockInStage } from '../lock-in-stage';
import { LockInSummary } from '../lock-in-summary';

type Props = {
  sessionId: number;
  micBlockedReason: string | null;
  onLeave: () => void;
};

export function LockInRun({ sessionId, micBlockedReason, onLeave: leave }: Props) {
  const registry = useContext(RegistryContext);
  function onLeave() {
    registry.refresh(lockInOfferAtom(sessionId));
    leave();
  }
  useAtomMount(spokenEffectsAtom);
  useAtomMount(spokenGuardAtom);
  const load = useAtomValue(lockInLoadAtom(sessionId));
  const reload = useAtomRefresh(lockInLoadAtom(sessionId));
  const run = useAtomValue(lockInRunAtom(sessionId));
  if (run === null) {
    if (AsyncResult.isFailure(load)) {
      return (
        <Notice
          className="rounded-control flex items-center gap-3 border"
          role="alert"
          tone="quiet"
        >
          <span className="flex-1">Could not open Lock it in.</span>
          <Button onClick={reload} size="sm" tone="secondary">
            Try again
          </Button>
          <Button onClick={onLeave} size="sm" tone="quiet">
            Back
          </Button>
        </Notice>
      );
    }
    return (
      <Notice role="status" tone="quiet">
        Opening Lock it in…
      </Notice>
    );
  }
  const { view, shown } = run;
  const isDone = view.finished && shown === null;
  return (
    <>
      <LockInHeader isDone={isDone} onLeave={onLeave} view={view} />
      {isDone && view.summary ? (
        <LockInSummary items={view.summary} onLeave={onLeave} />
      ) : (
        <LockInStage micBlockedReason={micBlockedReason} shown={shown} view={view} />
      )}
    </>
  );
}
