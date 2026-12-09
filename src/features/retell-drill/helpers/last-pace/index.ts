import type { RetellOutcomeView } from '../../types';

export function lastPace(outcome: RetellOutcomeView): number {
  const pace = outcome.result.metrics.find((metric) => metric.kind === 'pace');
  return Math.round(pace?.values[pace.values.length - 1] ?? 0);
}
