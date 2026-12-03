import type { ProgressSnapshot } from '../../types';
import { formatRate, latestValue } from '../progress-copy';

const OWN_WORDS_WEEKS = 4;

export type ProgressHighlights = {
  readonly mistakeRate: { readonly label: string; readonly fell: boolean } | null;
  readonly ownWords: number;
};

function earliestRate(series: readonly (number | null)[]): number | null {
  return series.find((value): value is number => value !== null) ?? null;
}

function mistakeRate(series: readonly (number | null)[]): ProgressHighlights['mistakeRate'] {
  const earliest = earliestRate(series);
  const latest = latestValue(series)?.value ?? null;
  if (earliest === null || latest === null) return null;
  if (earliest === latest) return { label: formatRate(latest), fell: false };
  return {
    label: `${formatRate(earliest)} → ${formatRate(latest)}`,
    fell: latest < earliest,
  };
}

function ownWords(perWeek: readonly (number | null)[]): number {
  return perWeek.slice(-OWN_WORDS_WEEKS).reduce<number>((total, value) => total + (value ?? 0), 0);
}

export function progressHighlights(progress: ProgressSnapshot): ProgressHighlights {
  return {
    mistakeRate: mistakeRate(progress.mistakes.per_100_words),
    ownWords: ownWords(progress.own_speech.per_week),
  };
}
