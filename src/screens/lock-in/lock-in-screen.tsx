import { LockInRun } from '@/features/mistake-run';
import type { LockInScreenProps } from './types';

export function LockInScreen({
  sessionId,
  micBlockedReason,
  onLeave,
  onDone,
  onRehearse,
}: LockInScreenProps) {
  return (
    <div className="mx-auto flex h-full w-full max-w-270 flex-col gap-6">
      <LockInRun
        micBlockedReason={micBlockedReason}
        onDone={onDone}
        onLeave={onLeave}
        onRehearse={onRehearse}
        sessionId={sessionId}
      />
    </div>
  );
}
