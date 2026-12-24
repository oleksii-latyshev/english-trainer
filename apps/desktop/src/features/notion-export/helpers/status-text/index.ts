import type { NotionStatus } from '@/core/ipc';

const SYNC_FORMAT = new Intl.DateTimeFormat('en-GB', {
  day: 'numeric',
  month: 'short',
  hour: '2-digit',
  minute: '2-digit',
});

function lastSyncText(lastSyncedAtMs: number | null): string {
  if (lastSyncedAtMs === null) return 'not synced yet';
  return `last synced ${SYNC_FORMAT.format(lastSyncedAtMs)}`;
}

export function statusText(status: NotionStatus): string {
  const workspace = status.workspace_name ?? 'Notion';
  const progress = status.is_syncing ? 'syncing…' : lastSyncText(status.last_synced_at_ms);
  return `${workspace} · ${progress}`;
}
