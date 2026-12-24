import type { ProgressSnapshot } from '../../types';

type Pace = ProgressSnapshot['pace'];

const PACE_TARGETS = [100, 120, 140, 160] as const;

export function paceVerdict(pace: Pace): string {
  if (pace.recent === null) return 'Your pace shows after a spoken conversation.';
  if (pace.is_below_target) {
    return `${pace.target - pace.recent} words per minute under your target`;
  }
  return 'At your target. Keep talking.';
}

export function paceTargetOptions(target: number): { value: number; label: string }[] {
  const values = PACE_TARGETS.some((value) => value === target)
    ? [...PACE_TARGETS]
    : [...PACE_TARGETS, target].sort((a, b) => a - b);
  return values.map((value) => ({ value, label: String(value) }));
}
