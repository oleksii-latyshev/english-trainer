import type { RehearsePass } from '../rehearse-blanks';

export const PASS_NAMES = ['Read it', 'With gaps', 'From memory'] as const;

const INSTRUCTIONS = [
  'Read your better answer aloud.',
  'Say it whole. Fill the blanks from memory.',
  'Say your answer from memory.',
] as const;

export const PEEKED_NOTE = 'Peeked · this pass counts as practice with help';

export type RehearseOutcome = {
  readonly passed: boolean;
  readonly peeked: boolean;
  readonly comesBackInDays: number | null;
};

export function passName(pass: RehearsePass): string {
  return PASS_NAMES[pass - 1];
}

export function passInstruction(pass: RehearsePass): string {
  return INSTRUCTIONS[pass - 1];
}

export function positionLine(position: number, total: number, pass: RehearsePass): string {
  return `Answer ${position + 1} of ${total} · ${passName(pass)}`;
}

export function verdict(passed: boolean): string {
  return passed ? 'You said every marked word.' : 'Almost. Some marked words are missing.';
}

export function nextLabel(pass: RehearsePass, isLast: boolean): string {
  if (pass < 3) return 'Next pass';
  return isLast ? 'Finish' : 'Next answer';
}

export function isFromMemory(outcome: RehearseOutcome): boolean {
  return outcome.passed && !outcome.peeked;
}

export function outcomeLabel(outcome: RehearseOutcome | undefined): string {
  if (outcome === undefined) return 'Not all yet · practice only';
  if (isFromMemory(outcome)) {
    if (outcome.comesBackInDays === null) return 'From memory';
    return `From memory · back in ${outcome.comesBackInDays} ${outcome.comesBackInDays === 1 ? 'day' : 'days'}`;
  }
  return outcome.peeked ? 'With Peek · practice only' : 'Not all yet · practice only';
}

export function betterOutcome(
  current: RehearseOutcome | undefined,
  next: RehearseOutcome,
): RehearseOutcome {
  if (current !== undefined && isFromMemory(current) && !isFromMemory(next)) return current;
  return next;
}

export function cardKey(target: { readonly sessionId: number; readonly sequence: number }): string {
  return `rehearse:${target.sessionId}:${target.sequence}`;
}
