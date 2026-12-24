import type { DrillNext, DrillStep } from '@/core/phrase-drill';

type Attempt = {
  readonly item: number;
  readonly step: DrillStep;
  readonly try_number: number;
  readonly passed: boolean;
};

export const STEP_NAMES = ['Learn it', 'Fill it in', 'Say it'] as const;

const STEP_ORDER: Record<DrillStep, number> = { learn: 0, fill: 1, say: 2 };

const STEP_LABELS: Record<DrillStep, string> = {
  learn: 'Learn it',
  fill: 'Fill it in',
  say: 'Say it',
};

const BUBBLES: Record<DrillStep, string> = {
  learn: 'A phrase from your answer. Have a look first.',
  fill: 'Now put it into a new sentence.',
  say: '',
};

export function stepIndex(step: DrillStep): number {
  return STEP_ORDER[step];
}

export function stepName(step: DrillStep): string {
  return STEP_LABELS[step];
}

export function bubbleText(step: DrillStep, question: string): string {
  return step === 'say' ? question : BUBBLES[step];
}

function isSameStep(attempt: Attempt, current: DrillNext): boolean {
  return attempt.item === current.item && attempt.step === current.step;
}

export function retriesLeft(attempts: readonly Attempt[], current: DrillNext): number {
  const missed = attempts.filter(
    (attempt) => attempt.try_number === 1 && attempt.step !== 'learn' && !attempt.passed,
  ).length;
  const done = attempts.filter(
    (attempt) => attempt.try_number === 2 && !isSameStep(attempt, current),
  ).length;
  return Math.max(missed - done, 1);
}

export function headLine(current: DrillNext, total: number, attempts: readonly Attempt[]): string {
  if (current.try_number === 2) {
    return `Once more at the end · ${retriesLeft(attempts, current)} left`;
  }
  return `Phrase ${current.item + 1} of ${total} · ${stepName(current.step)}`;
}

function quoted(words: readonly string[]): string {
  const marked = words.map((word) => `“${word}”`);
  const last = marked[marked.length - 1];
  if (marked.length < 2 || last === undefined) return marked.join('');
  return `${marked.slice(0, -1).join(', ')} and ${last}`;
}

export function missNote(missing: readonly string[]): string {
  if (missing.length === 0) return 'Not quite.';
  return `Not quite. ${quoted(missing)} ${missing.length === 1 ? 'is' : 'are'} missing.`;
}

export function verdict(step: DrillStep, passed: boolean, missing: readonly string[]): string {
  if (!passed) return missNote(missing);
  return step === 'fill' ? 'Right.' : 'You used it.';
}

export function nextLabel(isLast: boolean): string {
  return isLast ? 'Finish' : 'Next';
}

export function resultLabel(firstTry: boolean | null): string {
  return firstTry === true ? 'First try' : 'Second try';
}

export function summaryTitle(count: number): string {
  return count === 1 ? '1 new phrase to use.' : `${count} new phrases to use.`;
}

export const RETRY_QUEUED_NOTE = 'This one comes back once more at the end.';

export const RETRY_NOTE = 'Once more. Practice only.';
