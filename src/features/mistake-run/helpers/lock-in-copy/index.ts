import type { LockInView } from '@/core/mistakes';

const FIX_ROUND_NAME = 'Fix it';

const PRACTICE_ROUND_NAMES = ['Choose', 'Fill the gap', 'Write it', 'Say it'] as const;

const FIX_INSTRUCTION = 'Change the marked part. Type it or say it.';

const INSTRUCTIONS = [
  'Pick the version to keep.',
  'Type the missing words.',
  'Write the whole sentence the way you want to keep it.',
  'Say the sentence the way you want to keep it.',
] as const;

export const RETRY_INSTRUCTION = 'Once more. Practice only, it does not change your schedule.';

export const RETRY_QUEUED_NOTE = 'This one comes back once more at the end of the round.';

export function roundNames(hasFixRound: boolean): readonly string[] {
  return hasFixRound ? [FIX_ROUND_NAME, ...PRACTICE_ROUND_NAMES] : PRACTICE_ROUND_NAMES;
}

export function roundName(round: number): string {
  if (round === 0) return FIX_ROUND_NAME;
  return PRACTICE_ROUND_NAMES[Math.min(round, PRACTICE_ROUND_NAMES.length) - 1];
}

export function instruction(round: number, isRetry: boolean): string {
  if (round === 0) return FIX_INSTRUCTION;
  if (isRetry) return RETRY_INSTRUCTION;
  return INSTRUCTIONS[Math.min(round, INSTRUCTIONS.length) - 1];
}

export function roundNumber(view: Pick<LockInView, 'round' | 'has_fix_round'>): number {
  return view.has_fix_round ? view.round + 1 : view.round;
}

export function allRoundsLine(hasFixRound: boolean): string {
  return hasFixRound ? 'All five rounds' : 'All four rounds';
}

export function roundLine(view: LockInView): string {
  return `${roundName(view.round)} · round ${roundNumber(view)} of ${roundNames(view.has_fix_round).length} · ${view.position} of ${view.round_total}`;
}

export function stepLine(step: number): string {
  return `Moves to step ${step} of 4 in Mistakes · back tomorrow`;
}

export function cardKey(lockInId: number, round: number, mistakeId: number, isRetry: boolean) {
  return `lock-in:${lockInId}:${round}:${mistakeId}:${isRetry ? 2 : 1}`;
}
