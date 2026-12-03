import type { PracticeMode, StartStatus } from '../../types';

const READY_LABEL: Record<PracticeMode, string> = {
  voice: 'Talk to Eva',
  text_chat: 'Chat with Eva',
  write_then_speak: 'Write to Eva',
};

export function startLabel(mode: PracticeMode, status: StartStatus): string {
  if (status === 'restoring') return 'Restoring…';
  if (status === 'starting') return 'Starting…';
  return READY_LABEL[mode];
}
