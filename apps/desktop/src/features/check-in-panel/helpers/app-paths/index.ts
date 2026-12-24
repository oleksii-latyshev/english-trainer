export const CHECK_IN_SETTINGS_PATH = '/settings#check-ins';

export const MISTAKES_PATH = '/mistakes';

export function debriefPath(sessionId: number): string {
  return `/conversations/${sessionId}`;
}
