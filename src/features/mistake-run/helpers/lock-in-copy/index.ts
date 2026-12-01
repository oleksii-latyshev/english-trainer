import type { LockInView } from '@/core/mistakes';

export const ROUND_NAMES = ['Choose', 'Fill the gap', 'Write it', 'Say it'] as const;

const INSTRUCTIONS = [
  'Pick the version to keep.',
  'Type the missing words.',
  'Write the whole sentence the way you want to keep it.',
  'Say the sentence the way you want to keep it.',
] as const;

export const RETRY_INSTRUCTION = 'Once more. Practice only, it does not change your schedule.';

export const RETRY_QUEUED_NOTE = 'This one comes back once more at the end of the round.';

export function roundName(round: number): string {
  return ROUND_NAMES[Math.min(Math.max(round, 1), ROUND_NAMES.length) - 1];
}

export function instruction(round: number, isRetry: boolean): string {
  if (isRetry) return RETRY_INSTRUCTION;
  return INSTRUCTIONS[Math.min(Math.max(round, 1), INSTRUCTIONS.length) - 1];
}

export function roundLine(view: LockInView): string {
  return `${roundName(view.round)} · round ${view.round} of ${ROUND_NAMES.length} · ${view.position} of ${view.round_total}`;
}

export function stepLine(step: number): string {
  return `Moves to step ${step} of 4 in Mistakes · back tomorrow`;
}

export function cardKey(lockInId: number, round: number, mistakeId: number, isRetry: boolean) {
  return `lock-in:${lockInId}:${round}:${mistakeId}:${isRetry ? 2 : 1}`;
}
