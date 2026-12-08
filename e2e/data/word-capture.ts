import type { WordCapture } from '@/core/ipc/bindings/WordCapture';
import type { WordCaptureOverview } from '@/core/ipc/bindings/WordCaptureOverview';

export const selectedPhrase: WordCapture = {
  id: 1,
  text: 'ballpark figure',
  context: 'Can you give me a ballpark figure for the migration?',
  access: 'granted',
};

export const nothingSelected: WordCapture = { ...selectedPhrase, id: 2, text: '', context: '' };

export const accessNeeded: WordCapture = {
  id: 3,
  text: '',
  context: '',
  access: 'needed',
};

export const captureOff: WordCaptureOverview = {
  settings: { enabled: false, shortcut: 'Control+Alt+E' },
  supported: true,
  access_granted: false,
};
