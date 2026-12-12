import type { ModelAnswer } from '../../types';

export const EXAMPLE_NOT_READY = 'Eva’s example isn’t ready';

const STILL_WRITING =
  'She’s still writing it. Let’s go straight to Talk; the phrases of the day are pinned there.';

export function notReadyLine(answer: ModelAnswer | null): string {
  if (answer === null || answer.status !== 'failed') return STILL_WRITING;
  switch (answer.failure) {
    case 'quota':
      return 'Claude Code has reached its usage limit for now. Let’s go straight to Talk; the phrases of the day are pinned there.';
    case 'signed_out':
      return 'Claude Code is not signed in, so Eva could not write it. Let’s go straight to Talk; the phrases of the day are pinned there.';
    case 'unavailable':
      return 'Claude Code was not found, so Eva could not write it. Let’s go straight to Talk; the phrases of the day are pinned there.';
    case 'timeout':
      return 'Writing it took too long. Let’s go straight to Talk; the phrases of the day are pinned there.';
    default:
      return 'Eva could not write it today. Let’s go straight to Talk; the phrases of the day are pinned there.';
  }
}

function plural(count: number, one: string, many: string): string {
  return `${count} ${count === 1 ? one : many}`;
}

export function listenNote(answer: ModelAnswer, isDone: boolean): string {
  if (!isDone) return answer.status === 'ready' ? 'Skipped' : 'Not ready today';
  const shadowed = `${plural(answer.shadowed, 'sentence', 'sentences')} shadowed`;
  if (answer.gaps.length === 0) return shadowed;
  return `${answer.caught} of ${plural(answer.gaps.length, 'phrase', 'phrases')} caught · ${shadowed}`;
}

export function wrongGapLine(position: number, typed: string, answer: string): string {
  return `Gap ${position}: you wrote “${typed.trim()}”. Eva said “${answer}”.`;
}
