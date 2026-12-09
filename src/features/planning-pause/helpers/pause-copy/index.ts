export const FRAME_STEPS = [
  { label: 'Point', hint: 'your answer in one sentence' },
  { label: 'Reason', hint: 'why: because…' },
  { label: 'Example', hint: 'once, when…' },
  { label: 'Wrap-up', hint: 'so, overall…' },
] as const;

export function countdownLabel(seconds: number): string {
  return `${seconds}s`;
}
