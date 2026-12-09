export type RoundNumber = number;

export type RoundPlan = {
  readonly limitsMs: readonly number[];
  readonly rules: string;
};

const MS_PER_MINUTE = 60_000;
const MS_PER_SECOND = 1000;
const SECONDS_PER_MINUTE = 60;

export const RULES_LINE =
  'Tell it in 4 minutes, then again in 3, then in 2. Same story, a little faster each time.';

export const STANDARD_PLAN: RoundPlan = {
  limitsMs: [4 * MS_PER_MINUTE, 3 * MS_PER_MINUTE, 2 * MS_PER_MINUTE],
  rules: RULES_LINE,
};

function plural(count: number, unit: string): string {
  return `${count} ${unit}${count === 1 ? '' : 's'}`;
}

function spokenDuration(limitMs: number): string {
  const totalSeconds = Math.round(limitMs / MS_PER_SECOND);
  const minutes = Math.floor(totalSeconds / SECONDS_PER_MINUTE);
  const seconds = totalSeconds % SECONDS_PER_MINUTE;
  if (minutes === 0) return plural(seconds, 'second');
  const minutesText = plural(minutes, 'minute');
  return seconds === 0 ? minutesText : `${minutesText} ${seconds}`;
}

export function lessonPlan(roundSeconds: readonly number[]): RoundPlan {
  const limitsMs = roundSeconds.map((seconds) => seconds * MS_PER_SECOND);
  const [first = 0] = limitsMs;
  return { limitsMs, rules: `Tell it in ${spokenDuration(first)}.` };
}

export function rounds(plan: RoundPlan): readonly RoundNumber[] {
  return plan.limitsMs.map((_, index) => index + 1);
}

export function roundLimitMs(plan: RoundPlan, round: RoundNumber): number {
  return plan.limitsMs[round - 1] ?? 0;
}

export function announcement(plan: RoundPlan, round: RoundNumber, prompt: string): string {
  if (round === 1) return `${prompt} ${plan.rules}`;
  const lead = round === plan.limitsMs.length ? 'Last time' : 'Again';
  return `${lead}, in ${spokenDuration(roundLimitMs(plan, round))}.`;
}

export function countdownLabel(remainingMs: number): string {
  const totalSeconds = Math.max(0, Math.ceil(remainingMs / 1000));
  const minutes = Math.floor(totalSeconds / SECONDS_PER_MINUTE);
  const seconds = totalSeconds % SECONDS_PER_MINUTE;
  return `${minutes}:${String(seconds).padStart(2, '0')}`;
}

export function roundLabel(plan: RoundPlan, round: RoundNumber): string {
  if (plan.limitsMs.length === 1) return 'Tell it again';
  return `Round ${round} of ${plan.limitsMs.length}`;
}
