import { phrases } from '../data/daily-phrases';
import { writtenAnswer } from '../data/sessions';
import { wrapupSummary } from '../data/wrapup';
import { expect } from '../fixtures';
import type { FakeBackend } from '../fixtures/tauri';
import type { LessonPage } from '../pages/lesson-page';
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

export async function phrasesOfTheDay(lesson: LessonPage) {
  await lesson.nextPhrase.click();
  await lesson.startPractising.click();
  await lesson.buildSentence(phrases[0].build_sentence);
  await lesson.phraseNext.click();
  await lesson.buildSentence(phrases[1].build_sentence);
  await lesson.phraseNext.click();
  await lesson.fillGap(phrases[0].gap.answer);
  await lesson.phraseNext.click();
  await lesson.fillGap(phrases[1].gap.answer);
  await lesson.phraseNext.click();
  await lesson.answerTyped(phrases[0].examples[0]);
  await lesson.phraseNext.click();
  await lesson.answerTyped(phrases[1].examples[0]);
  await lesson.phraseNext.click();
  await lesson.phrasesNext.click();
}
