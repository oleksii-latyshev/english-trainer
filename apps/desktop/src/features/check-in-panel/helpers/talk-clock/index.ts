export type TalkClock = { readonly label: string; readonly isPastGoal: boolean };

function minutesAndSeconds(ms: number): string {
  const totalSeconds = Math.max(0, Math.floor(ms / 1000));
  return `${Math.floor(totalSeconds / 60)}:${String(totalSeconds % 60).padStart(2, '0')}`;
}

export function talkClock(elapsedMs: number, goalSeconds: number | null): TalkClock {
  if (goalSeconds === null) return { label: minutesAndSeconds(elapsedMs), isPastGoal: false };
  return {
    label: `${minutesAndSeconds(elapsedMs)} of ${minutesAndSeconds(goalSeconds * 1000)}`,
    isPastGoal: elapsedMs >= goalSeconds * 1000,
  };
}

export function elapsedTalkMs(
  activeDurationMs: number,
  snapshotAtMs: number,
  isClockRunning: boolean,
  nowMs: number,
): number {
  return activeDurationMs + (isClockRunning ? Math.max(0, nowMs - snapshotAtMs) : 0);
}
