import { RunBody, RunHeader } from '@/features/say-better';
import type { SayBetterScreenProps } from './types';

export function SayBetterScreen({ micBlockedReason, onLeave }: SayBetterScreenProps) {
  return (
    <div className="mx-auto flex h-full max-w-6xl flex-col gap-6">
      <RunHeader />
      <RunBody micBlockedReason={micBlockedReason} onLeave={onLeave} />
    </div>
  );
}
