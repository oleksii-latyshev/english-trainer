export const OFFER_MS = 60_000;
export const OFFER_TICK_MS = 100;

export function offerStep(remainingMs: number): number {
  return Math.max(0, remainingMs - OFFER_TICK_MS);
}

export function offerShare(remainingMs: number): number {
  return Math.min(100, Math.max(0, (remainingMs / OFFER_MS) * 100));
}
