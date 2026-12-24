const LONG_PAUSE_MS = 1000;
const SILENT_LEVEL = 0.3;

export type PauseTracker = {
  readonly silentSinceMs: number | null;
  readonly longPauses: number;
};

export const NO_PAUSES: PauseTracker = { silentSinceMs: null, longPauses: 0 };

export function trackPause(tracker: PauseTracker, atMs: number, level: number): PauseTracker {
  if (level < SILENT_LEVEL) {
    return tracker.silentSinceMs === null ? { ...tracker, silentSinceMs: atMs } : tracker;
  }
  if (tracker.silentSinceMs === null) return tracker;
  const wasLong = atMs - tracker.silentSinceMs > LONG_PAUSE_MS;
  return { silentSinceMs: null, longPauses: tracker.longPauses + (wasLong ? 1 : 0) };
}
