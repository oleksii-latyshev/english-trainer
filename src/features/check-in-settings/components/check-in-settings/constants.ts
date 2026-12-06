import type { CheckInSettings } from '@/core/check-in';

export const EVERY_OPTIONS = [
  { value: 'hour', label: 'Every hour' },
  { value: 'two_hours', label: '2 hours' },
  { value: 'three_hours', label: '3 hours' },
] as const satisfies readonly { value: CheckInSettings['every']; label: string }[];
