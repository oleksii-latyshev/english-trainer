import type { ShadowRun } from '../../types';

export type ShadowSummary = {
  readonly shadowed: number;
  readonly heard: number;
  readonly total: number;
};

export function shadowSummary(run: ShadowRun): ShadowSummary {
  const takes = run.takes.filter((take) => take !== null);
  return {
    shadowed: takes.length,
    heard: takes.reduce((sum, { take }) => sum + take.heard, 0),
    total: takes.reduce((sum, { take }) => sum + take.total, 0),
  };
}

export function summaryLine({ shadowed, heard, total }: ShadowSummary, chunks: number): string {
  if (shadowed === 0) return 'You listened to every chunk without saying them.';
  const said = shadowed === chunks ? `all ${chunks} chunks` : `${shadowed} of ${chunks} chunks`;
  return `You shadowed ${said} · ${heard} of ${total} words heard.`;
}

export function isFinished(run: ShadowRun): boolean {
  return run.index >= run.chunks.length;
}
