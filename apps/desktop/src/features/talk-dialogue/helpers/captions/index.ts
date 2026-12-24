import type { PracticeDialogue } from '../../types';
import type { DialogueMessage } from '../dialogue-messages';

const CAPTION_LIMIT = 3;

export type MarkedText = {
  readonly before: string;
  readonly match: string;
  readonly after: string;
};

export function markWords(text: string, words: string | null): MarkedText | null {
  if (words === null || words === '') return null;
  const start = text.toLowerCase().indexOf(words.toLowerCase());
  if (start < 0) return null;
  const end = start + words.length;
  return { before: text.slice(0, start), match: text.slice(start, end), after: text.slice(end) };
}

export function lastCaptions(
  messages: readonly DialogueMessage[],
  pendingReply: string | undefined,
  taken: number,
): DialogueMessage[] {
  const all =
    pendingReply === undefined
      ? messages
      : [...messages, { id: 'msg-streaming', sender: 'assistant' as const, text: pendingReply }];
  const room = Math.max(0, CAPTION_LIMIT - taken);
  return room === 0 ? [] : all.slice(-room);
}

export function notedCount(dialogue: PracticeDialogue | null): number {
  const coaching = dialogue?.coaching ?? [];
  return coaching.filter(
    (answer) => answer?.state === 'ready' && answer.feedback.focus_feedback.length > 0,
  ).length;
}

export function isLatestReplyFromBackup(dialogue: PracticeDialogue | null): boolean {
  return dialogue?.turns.slice(-1)[0]?.answered_by?.is_backup === true;
}
