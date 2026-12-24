import { describe, expect, it } from 'bun:test';
import { isLatestReplyFromBackup, lastCaptions, markWords, notedCount } from '../helpers/captions';
import type { DialogueMessage } from '../helpers/dialogue-messages';
import type { PracticeDialogue } from '../types';

const messages: DialogueMessage[] = ['one', 'two', 'three', 'four'].map((text) => ({
  id: text,
  sender: 'assistant',
  text,
}));

function texts(captions: DialogueMessage[]) {
  return captions.map((caption) => caption.text);
}

describe('captions of the call', () => {
  it('keeps only the last three, counting the reply that is still arriving', () => {
    expect(texts(lastCaptions(messages, undefined, 0))).toEqual(['two', 'three', 'four']);
    expect(texts(lastCaptions(messages, 'five', 0))).toEqual(['three', 'four', 'five']);
  });

  it('leaves room for the live transcript and a word Eva looked up', () => {
    expect(texts(lastCaptions(messages, undefined, 1))).toEqual(['three', 'four']);
    expect(texts(lastCaptions(messages, undefined, 3))).toEqual([]);
  });

  it('marks the corrected words whatever their case', () => {
    expect(markWords('Oh nice! I went there.', 'i went')).toEqual({
      before: 'Oh nice! ',
      match: 'I went',
      after: ' there.',
    });
    expect(markWords('Oh nice!', 'I went')).toBeNull();
    expect(markWords('Oh nice!', null)).toBeNull();
  });
});

describe('call summary', () => {
  const dialogue = {
    turns: [{ answered_by: null }, { answered_by: { is_backup: true } }],
    coaching: [
      { state: 'ready', feedback: { focus_feedback: [{}] } },
      { state: 'ready', feedback: { focus_feedback: [] } },
      { state: 'pending' },
    ],
  } as unknown as PracticeDialogue;

  it('counts the answers whose coaching found something', () => {
    expect(notedCount(dialogue)).toBe(1);
    expect(notedCount(null)).toBe(0);
  });

  it('knows when the latest reply came from the backup', () => {
    expect(isLatestReplyFromBackup(dialogue)).toBe(true);
    expect(isLatestReplyFromBackup(null)).toBe(false);
  });
});
