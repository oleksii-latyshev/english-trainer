import { shortDate } from '@/shared/helpers/short-date';
import type { ConnectorProgress } from '../../types';

export function connectorStatus(connector: ConnectorProgress): string {
  return connector.done_on === null ? 'This week' : `Done ${shortDate(connector.done_on)}`;
}

export function connectorStreakLine(connector: ConnectorProgress): string | null {
  if (connector.is_done) return null;
  return `${connector.streak} of ${connector.needed} conversations with it at least twice so far.`;
}
