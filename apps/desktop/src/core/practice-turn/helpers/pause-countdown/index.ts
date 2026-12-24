export const PLANNING_PAUSE_SECONDS = 20;

export function remainingPauseSeconds(startedAtMs: number, nowMs: number): number {
  return Math.max(0, Math.ceil((startedAtMs + PLANNING_PAUSE_SECONDS * 1000 - nowMs) / 1000));
}
