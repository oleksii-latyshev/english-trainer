import type { SystemPermissions } from '@/core/ipc';

type PermissionState = SystemPermissions[keyof SystemPermissions];

export type PermissionRow = {
  id: keyof SystemPermissions;
  title: string;
  purpose: string;
  status: string;
  isAllowed: boolean;
};

const STATUS: Record<PermissionState, string> = {
  allowed: 'Allowed',
  not_allowed: 'Not allowed',
  not_asked: 'Not asked yet',
  unknown: 'Unknown',
};

const PERMISSIONS: ReadonlyArray<Pick<PermissionRow, 'id' | 'title' | 'purpose'>> = [
  {
    id: 'microphone',
    title: 'Microphone',
    purpose: 'To hear your answers. Asked when you first record.',
  },
  {
    id: 'notifications',
    title: 'Notifications',
    purpose: 'For nudges. Asked when you turn on Nudge me in Check-ins.',
  },
  {
    id: 'focus',
    title: 'Focus status',
    purpose: 'So a check-in card can wait while Focus is on. Asked when you turn on the card.',
  },
  {
    id: 'accessibility',
    title: 'Accessibility',
    purpose:
      'To read the text you select when you press the shortcut. Asked when you turn on Words from other apps.',
  },
];

export function permissionRows(permissions: SystemPermissions): PermissionRow[] {
  return PERMISSIONS.map((permission) => ({
    ...permission,
    status: STATUS[permissions[permission.id]],
    isAllowed: permissions[permission.id] === 'allowed',
  }));
}
