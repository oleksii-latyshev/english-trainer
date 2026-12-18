import type { PromptStatus } from '@/core/check-in';
import { timeOfDay, timeOfMinute } from '../clock-time';

export type FooterAction = 'busy' | 'resume' | 'settings';

export type FooterCopy = {
  readonly line: string;
  readonly action: FooterAction | null;
  readonly isNotice: boolean;
};

const ACTION_LABELS: Record<FooterAction, string> = {
  busy: 'Busy 1 h',
  resume: 'Resume',
  settings: 'Settings',
};

export function footerActionLabel(action: FooterAction): string {
  return ACTION_LABELS[action];
}

export function footerCopy(status: PromptStatus): FooterCopy {
  switch (status.kind) {
    case 'on':
      return { line: 'Prompts on · next one at a break', action: 'busy', isNotice: false };
    case 'busy':
      return {
        line: `Quiet until ${timeOfDay(status.until_ms)} (Busy)`,
        action: 'resume',
        isNotice: false,
      };
    case 'focus':
      return {
        line: 'Focus is on, so prompts wait. Everything here still works.',
        action: null,
        isNotice: true,
      };
    case 'off':
      return { line: 'Prompts are off', action: 'settings', isNotice: false };
    case 'quiet_hours':
      return {
        line: `Quiet hours · prompts return at ${timeOfMinute(status.until_minute)}`,
        action: null,
        isNotice: false,
      };
    case 'done_for_today':
      return {
        line: 'Done for today · prompts return tomorrow',
        action: null,
        isNotice: false,
      };
    case 'weekend':
      return { line: 'Weekend · prompts return on Monday', action: null, isNotice: false };
  }
}
