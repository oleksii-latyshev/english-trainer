import type { ClaudeLogin } from '@/core/ipc';

export const SIGN_IN_COMMAND = 'claude auth login';
export const INSTALL_COMMAND = 'curl -fsSL https://claude.ai/install.sh | bash';

export type LoginNoticeCopy = {
  readonly tone: 'plain' | 'warn';
  readonly message: string;
  readonly steps: string;
  readonly commands: readonly string[];
};

const TALKING_STILL_WORKS = 'Talking still works, but Eva cannot check your answers.';
const SIGN_IN_STEPS =
  'Open Terminal, run this command, sign in in the browser, then come back here.';

function daysLabel(days: number): string {
  return days === 1 ? '1 day' : `${days} days`;
}

export function loginNoticeCopy(login: ClaudeLogin): LoginNoticeCopy | null {
  switch (login.state) {
    case 'signed_in':
    case 'unknown':
      return null;
    case 'signed_out':
      return {
        tone: 'warn',
        message: `Claude Code is not signed in. ${TALKING_STILL_WORKS}`,
        steps: SIGN_IN_STEPS,
        commands: [SIGN_IN_COMMAND],
      };
    case 'expired':
      return {
        tone: 'warn',
        message: `Your Claude Code sign-in has ended. ${TALKING_STILL_WORKS}`,
        steps: SIGN_IN_STEPS,
        commands: [SIGN_IN_COMMAND],
      };
    case 'not_installed':
      return {
        tone: 'warn',
        message: `Claude Code is not installed. ${TALKING_STILL_WORKS}`,
        steps:
          'Open Terminal, run these two commands one after the other, sign in in the browser, then come back here.',
        commands: [INSTALL_COMMAND, SIGN_IN_COMMAND],
      };
    case 'expires_soon':
      return {
        tone: 'plain',
        message:
          login.days_left === null
            ? 'Your Claude Code sign-in ends soon.'
            : `Your Claude Code sign-in ends in ${daysLabel(login.days_left)}.`,
        steps: 'To renew it, open Terminal and run this command.',
        commands: [SIGN_IN_COMMAND],
      };
    default:
      return login.state satisfies never;
  }
}
