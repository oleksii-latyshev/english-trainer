const TRANSLATABLE_PATHS = new Set(['/conversation', '/memory', '/memory/review', '/summary']);

const MISTAKES_PATH = '/mistakes';

const LOCK_IN_PATH = '/lock-in';

export function isTranslatablePath(pathname: string): boolean {
  return (
    TRANSLATABLE_PATHS.has(pathname) ||
    pathname.startsWith(`${LOCK_IN_PATH}/`) ||
    pathname === MISTAKES_PATH ||
    pathname.startsWith(`${MISTAKES_PATH}/`)
  );
}
