import { writtenAnswer } from '../data/sessions';
import { wrapupSummary } from '../data/wrapup';
import { expect } from '../fixtures';
import type { FakeBackend } from '../fixtures/tauri';
import type { TalkPage } from '../pages/talk-page';

export function prepareConversation(tauri: FakeBackend, pendingCoaching = 0) {
  tauri.coaching.available();
  tauri.speech.grantMicrophone();
  tauri.wrapup.finishingWith(wrapupSummary(pendingCoaching));
}

export async function talkOnce(talk: TalkPage) {
  await expect(talk.openingQuestion).toBeVisible();
  await talk.composer.typeInsteadAndSend(writtenAnswer);
  await expect(talk.reply).toBeVisible();
  await talk.finish();
}
