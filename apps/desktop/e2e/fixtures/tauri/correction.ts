import type { Page } from '@playwright/test';
import type { ConversationTurn } from '@/core/ipc/bindings/ConversationTurn';

type CorrectedReply = {
  reply: string;
  question: string;
  words: string;
};

async function installCorrection(page: Page, correction: CorrectedReply) {
  await page.addInitScript((seed: CorrectedReply) => {
    const original = window.__TAURI_INTERNALS__.invoke;
    let isPending = true;
    window.__TAURI_INTERNALS__.invoke = async (command, args = {}) => {
      const result = await original(command, args);
      if (command !== 'send_practice_turn' || !isPending) return result;
      isPending = false;
      const dialogue = window.__ET_HARNESS__.dialogue;
      const saved = dialogue?.turns.slice(-1)[0];
      if (saved) {
        saved.assistant_reply = seed.reply;
        saved.assistant_question = seed.question;
      }
      return {
        ...(result as ConversationTurn),
        spoken_reply: seed.reply,
        question: seed.question,
        corrected_words: seed.words,
      };
    };
  }, correction);
}

export class CorrectionBackend {
  private correction: CorrectedReply | null = null;

  constructor(private readonly page: Page) {}

  onNextAnswer(correction: CorrectedReply): this {
    this.correction = correction;
    return this;
  }

  get enabled(): boolean {
    return this.correction !== null;
  }

  async install(): Promise<void> {
    if (this.correction) await installCorrection(this.page, this.correction);
  }
}
