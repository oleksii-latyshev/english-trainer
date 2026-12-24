import type { CheckInSettings } from '@/core/check-in';

export const PER_DAY_OPTIONS = [
  { value: 'rarely', label: 'Rarely' },
  { value: 'sometimes', label: 'Sometimes' },
  { value: 'often', label: 'Often' },
] as const satisfies readonly { value: CheckInSettings['per_day']; label: string }[];
