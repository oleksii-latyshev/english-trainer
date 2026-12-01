import { RehearseRun } from '@/features/say-better';
import type { RehearseScreenProps } from './types';

export function RehearseScreen({ sessionId, micBlockedReason, onLeave }: RehearseScreenProps) {
  return (
    <div className="mx-auto flex h-full w-full max-w-270 flex-col gap-6">
      <RehearseRun micBlockedReason={micBlockedReason} onLeave={onLeave} sessionId={sessionId} />
    </div>
  );
}
