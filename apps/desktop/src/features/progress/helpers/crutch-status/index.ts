import { shortDate } from '@/shared/helpers/short-date';
import type { CrutchProgress } from '../../types';

export function crutchStatus(crutch: CrutchProgress): string {
  return crutch.done_on === null ? 'This week' : `Done ${shortDate(crutch.done_on)}`;
}

export function crutchCalmLine(crutch: CrutchProgress): string | null {
  if (crutch.is_done) return null;
  return `${crutch.calm_conversations} of ${crutch.calm_needed} calm conversations so far. Instead: ${crutch.replacement}.`;
}
