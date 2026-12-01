import { useAtomMount, useAtomRefresh, useAtomValue } from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { Button } from '@/shared/ui/button';
import { Notice } from '@/shared/ui/notice';
import {
  rehearsalRunAtom,
  rehearseEffectsAtom,
  rehearseGuardAtom,
  rehearseStateAtom,
} from '../../model/rehearse';
import { RehearseHeader } from '../rehearse-header';
import { RehearseStage } from '../rehearse-stage';
import { RehearseSummary } from '../rehearse-summary';

type Props = {
  sessionId: number | null;
  micBlockedReason: string | null;
  onLeave: () => void;
};

export function RehearseRun({ sessionId, micBlockedReason, onLeave }: Props) {
  useAtomMount(rehearseEffectsAtom);
  useAtomMount(rehearseGuardAtom);
  const load = useAtomValue(rehearsalRunAtom(sessionId));
  const reload = useAtomRefresh(rehearsalRunAtom(sessionId));
  const { index, pass } = useAtomValue(rehearseStateAtom);
  return AsyncResult.match(load, {
    onInitial: () => (
      <Notice role="status" tone="quiet">
        Opening Rehearse…
      </Notice>
    ),
    onFailure: () => (
      <Notice className="rounded-control flex items-center gap-3 border" role="alert" tone="quiet">
        <span className="flex-1">Could not open Rehearse.</span>
        <Button onClick={reload} size="sm" tone="secondary">
          Try again
        </Button>
        <Button onClick={onLeave} size="sm" tone="quiet">
          Back
        </Button>
      </Notice>
    ),
    onSuccess: ({ value: run }) => {
      const card = run.cards[index];
      if (run.cards.length === 0) {
        return (
          <Notice
            className="rounded-control flex items-center gap-3 border"
            role="status"
            tone="quiet"
          >
            <span className="flex-1">No better answers to rehearse yet.</span>
            <Button onClick={onLeave} size="sm" tone="quiet">
              Back
            </Button>
          </Notice>
        );
      }
      return (
        <>
          <RehearseHeader
            isDone={card === undefined}
            onLeave={onLeave}
            pass={pass}
            position={index}
            total={run.cards.length}
          />
          {card === undefined ? (
            <RehearseSummary onLeave={onLeave} run={run} />
          ) : (
            <RehearseStage
              card={card}
              isLast={index >= run.cards.length - 1}
              key={`${card.session_id}:${card.sequence}:${pass}`}
              micBlockedReason={micBlockedReason}
              pass={pass}
            />
          )}
        </>
      );
    },
  });
}
