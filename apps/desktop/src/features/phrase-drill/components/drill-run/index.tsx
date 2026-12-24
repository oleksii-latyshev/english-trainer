import { RegistryContext, useAtom, useAtomMount, useAtomValue } from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { useContext } from 'react';
import { phraseDrillUpdatesAtom } from '@/core/phrase-drill';
import { headLine, STEP_NAMES, stepIndex } from '../../helpers/drill-copy';
import { type DrillKey, drillLoadAtom, drillRunAtom, retryDrillAtom } from '../../model/run';
import { spokenEffectsAtom, spokenGuardAtom } from '../../model/spoken';
import { DrillHeader } from '../drill-header';
import { DrillStage } from '../drill-stage';
import { DrillSummary } from '../drill-summary';
import { DrillWaiting } from '../drill-waiting';

type Props = {
  sessionId: DrillKey;
  micBlockedReason: string | null;
  onLeave: () => void;
};

export function DrillRun({ sessionId, micBlockedReason, onLeave }: Props) {
  const registry = useContext(RegistryContext);
  useAtomMount(spokenEffectsAtom);
  useAtomMount(spokenGuardAtom);
  useAtomMount(phraseDrillUpdatesAtom);
  const load = useAtomValue(drillLoadAtom(sessionId));
  const run = useAtomValue(drillRunAtom(sessionId));
  const [retried, retry] = useAtom(retryDrillAtom);
  if (run === null) {
    const kind = AsyncResult.isFailure(load) ? 'unavailable' : 'opening';
    return (
      <DrillWaiting
        isRetrying={false}
        kind={kind}
        onLeave={onLeave}
        onRetry={() => registry.refresh(drillLoadAtom(sessionId))}
      />
    );
  }
  const { view, shown } = run;
  const retryId = view.session_id ?? sessionId;
  if (view.state !== 'ready') {
    return (
      <DrillWaiting
        isRetrying={AsyncResult.isWaiting(retried)}
        kind={view.state}
        onLeave={onLeave}
        onRetry={() => retryId !== null && retry({ key: sessionId, sessionId: retryId })}
      />
    );
  }
  const step = shown?.step ?? view.next;
  if (step === null) return <DrillSummary items={view.items} onLeave={onLeave} />;
  const item = view.items[step.item];
  if (item === undefined) return null;
  return (
    <>
      <DrillHeader
        names={STEP_NAMES}
        title="Rehearse"
        isRetry={step.try_number === 2}
        line={headLine(step, view.items.length, view.attempts)}
        onLeave={onLeave}
        reached={stepIndex(step.step)}
      />
      <DrillStage
        item={item}
        micBlockedReason={micBlockedReason}
        runKey={sessionId}
        shown={shown}
        step={step}
        view={view}
      />
    </>
  );
}
