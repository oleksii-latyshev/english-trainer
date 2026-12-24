import type { SayBetterResult } from '@/core/say-better';

export function cardKey(target: { readonly sessionId: number; readonly sequence: number }): string {
  return `${target.sessionId}:${target.sequence}`;
}

export function progressLabel(position: number, total: number): string {
  return `${position + 1} of ${total}`;
}

function dayCount(days: number): string {
  return days === 1 ? 'tomorrow' : `in ${days} days`;
}

export function resultNote(result: SayBetterResult): string {
  if (result.left_queue) return 'You said it twice. This one is yours now.';
  const back = dayCount(result.comes_back_in_days ?? 1);
  return result.passed
    ? `You said it. This one comes back ${back}.`
    : `Not all of it yet. This one comes back ${back}.`;
}

export function outcomeLabel(result: SayBetterResult | undefined): string {
  if (result === undefined) return 'Skipped';
  return result.passed ? 'Said it' : 'Back soon';
}

export function tallyLine(passed: number, total: number): string {
  if (total === 0) return 'You did not say any answer this time.';
  if (passed === total) return 'You said all of them better.';
  if (passed === 0) return 'None this time. They come back soon.';
  return `You said ${passed} of ${total} better.`;
}

export function actionLabel(dueCount: number): string {
  return dueCount > 0 ? `Say it better (${dueCount})` : 'Say it better';
}
