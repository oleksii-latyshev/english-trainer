import type { GoalStatus } from '../../types';

type StatusView = {
  readonly label: string;
  readonly tone: 'neutral' | 'success' | 'warning';
};

const STATUS_VIEW: Record<GoalStatus, StatusView> = {
  checking: { label: 'Checking the goal…', tone: 'neutral' },
  reached: { label: 'Goal reached', tone: 'success' },
  not_reached: { label: 'Not reached yet', tone: 'warning' },
};

export function goalStatusView(status: GoalStatus): StatusView {
  return STATUS_VIEW[status];
}

export function offersPhrases(status: GoalStatus, phrases: readonly string[]): boolean {
  return status === 'not_reached' && phrases.length > 0;
}
