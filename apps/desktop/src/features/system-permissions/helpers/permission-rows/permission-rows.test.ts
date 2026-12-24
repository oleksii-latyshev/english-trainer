import { expect, it } from 'bun:test';
import { permissionRows } from '.';

it('names each permission with its state', () => {
  const rows = permissionRows({
    microphone: 'allowed',
    notifications: 'not_asked',
    focus: 'unknown',
    accessibility: 'not_allowed',
  });

  expect(rows.map((row) => [row.title, row.status, row.isAllowed])).toEqual([
    ['Microphone', 'Allowed', true],
    ['Notifications', 'Not asked yet', false],
    ['Focus status', 'Unknown', false],
    ['Accessibility', 'Not allowed', false],
  ]);
});
