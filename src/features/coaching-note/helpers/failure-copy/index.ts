import type { CoachingFailure, TurnCoaching } from '../../types';

export type FailureCopy = {
  readonly message: string;
  readonly command: string | null;
};

const SIGN_IN_COMMAND = 'claude auth login';

const FAILURE_RANK: readonly CoachingFailure[] = ['signed_out', 'unavailable', 'timeout', 'other'];

export function answerFailureCopy(reason: CoachingFailure): FailureCopy {
  switch (reason) {
    case 'signed_out':
      return {
        message: 'Claude Code is not signed in. Run this in Terminal, then Retry:',
        command: SIGN_IN_COMMAND,
      };
    case 'unavailable':
      return { message: 'Claude Code was not found. Install it, then Retry.', command: null };
    case 'timeout':
      return { message: 'Checking this answer took too long.', command: null };
    case 'other':
      return { message: 'Couldn’t check this answer.', command: null };
  }
}

function reasonCopy(reason: CoachingFailure): FailureCopy {
  switch (reason) {
    case 'signed_out':
      return {
        message: 'Claude Code is not signed in. Sign in, then go back and Retry.',
        command: null,
      };
    case 'unavailable':
      return {
        message: 'Claude Code was not found. Install it, then go back and Retry.',
        command: null,
      };
    case 'timeout':
      return { message: 'Checking took too long. Go back and Retry.', command: null };
    case 'other':
      return { message: 'Go back and Retry.', command: null };
  }
}

export function uncheckedCopy(coaching: readonly (TurnCoaching | undefined)[]): FailureCopy | null {
  const reasons = coaching.flatMap((state) => (state?.state === 'failed' ? [state.reason] : []));
  const reason = FAILURE_RANK.find((candidate) => reasons.includes(candidate));
  if (!reason) return null;
  const count =
    reasons.length === coaching.length
      ? 'None of your answers could be checked.'
      : `${reasons.length} of ${coaching.length} answers could not be checked.`;
  const copy = reasonCopy(reason);
  return { message: `${count} ${copy.message}`, command: copy.command };
}
