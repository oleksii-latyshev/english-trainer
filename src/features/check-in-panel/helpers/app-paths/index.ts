export const CHECK_IN_SETTINGS_PATH = '/settings#check-ins';

export function debriefPath(sessionId: number): string {
  return `/conversations/${sessionId}`;
}
