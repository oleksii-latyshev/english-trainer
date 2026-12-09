import { WorkWritingRun } from '@/features/work-writing';
import type { WriteForWorkScreenProps } from './types';

export function WriteForWorkScreen({ micBlockedReason, onLeave }: WriteForWorkScreenProps) {
  return <WorkWritingRun micBlockedReason={micBlockedReason} onLeave={onLeave} />;
}
