import { useAtomValue } from '@effect/atom-react';
import type { ReactNode } from 'react';
import type { SessionDetails } from '@/core/practice-session';
import { callLabel, elapsedSessionMs } from '../../helpers/session-progress';
import { secondTickAtom, timingAtom } from '../../model/header-atoms';
import { TimingPopover } from '../timing-popover';

type Props = {
  session: SessionDetails;
  children?: ReactNode;
};

export function CallHeader({ session, children }: Props) {
  const tick = useAtomValue(secondTickAtom);
  const now = tick._tag === 'Success' ? tick.value : performance.now();
  const timing = useAtomValue(timingAtom);
  const elapsedMs = elapsedSessionMs(
    session.activeDurationMs,
    session.clockSnapshotAtMs,
    session.isClockRunning,
    now,
  );
  return (
    <header className="flex w-full shrink-0 items-center justify-between gap-4 px-8 pt-5">
      <div className="flex min-w-0 flex-col gap-0.5">
        <h1 className="text-title m-0 truncate font-bold">{session.topicLabel}</h1>
        <span className="text-caption text-muted">
          {callLabel(session.durationGoalSeconds, elapsedMs)}
        </span>
      </div>
      <div className="flex shrink-0 items-center gap-2">
        <TimingPopover timing={timing} />
        {children}
      </div>
    </header>
  );
}
