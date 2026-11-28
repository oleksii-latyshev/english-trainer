export type RoundNumber = 1 | 2 | 3;

export const ROUNDS: readonly RoundNumber[] = [1, 2, 3];

const ROUND_MINUTES: Readonly<Record<RoundNumber, number>> = { 1: 4, 2: 3, 3: 2 };

const MS_PER_MINUTE = 60_000;
const SECONDS_PER_MINUTE = 60;

export const RULES_LINE =
  'Tell it in 4 minutes, then again in 3, then in 2. Same story, a little faster each time.';

export function roundLimitMs(round: RoundNumber): number {
  return ROUND_MINUTES[round] * MS_PER_MINUTE;
}

export function announcement(round: RoundNumber, prompt: string): string {
  if (round === 1) return `${prompt} ${RULES_LINE}`;
  if (round === 2) return 'Again, in 3 minutes.';
  return 'Last time, in 2 minutes.';
}

export function countdownLabel(remainingMs: number): string {
  const totalSeconds = Math.max(0, Math.ceil(remainingMs / 1000));
  const minutes = Math.floor(totalSeconds / SECONDS_PER_MINUTE);
  const seconds = totalSeconds % SECONDS_PER_MINUTE;
  return `${minutes}:${String(seconds).padStart(2, '0')}`;
}

export function roundLabel(round: RoundNumber): string {
  return `Round ${round} of ${ROUNDS.length}`;
}
