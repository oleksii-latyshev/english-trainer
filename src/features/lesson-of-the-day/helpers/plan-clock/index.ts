export const PLAN_SECONDS = 60;

const MS_PER_SECOND = 1000;

export function secondsLeft(startedAtMs: number, nowMs: number): number {
  const elapsed = Math.floor((nowMs - startedAtMs) / MS_PER_SECOND);
  return Math.min(PLAN_SECONDS, Math.max(0, PLAN_SECONDS - elapsed));
}

export function clockLabel(seconds: number): string {
  return `${seconds} ${seconds === 1 ? 'second' : 'seconds'} left to plan`;
}
