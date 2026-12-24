import { expect, it } from 'bun:test';
import { statusText } from '.';

const CONNECTED = {
  connected: true,
  folder_title: 'English',
  workspace_name: 'Mine',
  last_synced_at_ms: null,
  last_error: null,
  is_syncing: false,
};

it('says where the data goes and how fresh it is', () => {
  expect(statusText(CONNECTED)).toBe('Mine · not synced yet');
  expect(statusText({ ...CONNECTED, is_syncing: true })).toBe('Mine · syncing…');
  expect(statusText({ ...CONNECTED, last_synced_at_ms: 1_000 })).toStartWith('Mine · last synced ');
});
