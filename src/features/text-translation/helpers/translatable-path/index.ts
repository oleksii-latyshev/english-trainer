import { FIRST_RUN_PATH } from '@/core/first-run';

const SETTINGS_PATH = '/settings';

export function isTranslatablePath(pathname: string): boolean {
  const isSettings = pathname === SETTINGS_PATH || pathname.startsWith(`${SETTINGS_PATH}/`);
  return !isSettings && pathname !== FIRST_RUN_PATH;
}
