const SELF_TALK_SECONDS = 60;

export type SelfTalkClock = { readonly label: string; readonly isOver: boolean };

export function selfTalkClock(elapsedMs: number): SelfTalkClock {
  const leftSeconds = Math.max(0, Math.ceil(SELF_TALK_SECONDS - elapsedMs / 1000));
  return {
    label: `${Math.floor(leftSeconds / 60)}:${String(leftSeconds % 60).padStart(2, '0')} left`,
    isOver: elapsedMs >= SELF_TALK_SECONDS * 1000,
  };
}
