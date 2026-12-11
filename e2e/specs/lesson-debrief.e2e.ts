import { lessonPhrases } from '../data/lesson';
import { lockInItems } from '../data/lock-in';
import { expect, test } from '../fixtures';
import { prepareConversation, talkOnce } from './lesson-flow';

test('the lesson Debrief opens with the three main fixes and keeps every answer one click away', async ({
  app,
  talk,
  lesson,
  lockIn,
  tauri,
}) => {
  prepareConversation(tauri);
  tauri.lockIn.offering();
  await app.open();
  await lesson.startLesson.click();
  await lesson.talkToEva.click();
  await talkOnce(talk);
  await tauri.coaching.checkEveryAnswer();

  await expect(lesson.debrief).toContainText('Three things to fix');
  await expect(lesson.debriefStatus).toHaveText('From 1 answer. Lock it in drills these next.');
  const [first, , third] = lockInItems;
  await expect(lesson.mainFix(1)).toContainText(first.rule_title);
  await expect(lesson.mainFix(1)).toContainText('Repeated today');
  await expect(lesson.mainFix(1)).toContainText(first.said);
  await expect(lesson.mainFix(1)).toContainText(first.corrected);
  await expect(lesson.mainFix(1)).toContainText(first.explanation);
  await expect(lesson.mainFix(3)).toContainText(third.corrected);
  await expect(lesson.mainFix(3)).not.toContainText('Repeated today');
  await lesson.allAnswers.click();
  await expect(lesson.mainFixes).toHaveCount(0);
  await lesson.backToFixes.click();
  await expect(lesson.mainFixes).toBeVisible();

  await lesson.debriefLockIn.click();
  await expect(lockIn.heading).toBeVisible();
});

test('the Debrief fills in while Eva reviews and never holds Lock it in', async ({
  app,
  talk,
  lesson,
  lockIn,
  tauri,
}) => {
  prepareConversation(tauri, 1);
  await app.open();
  await lesson.startLesson.click();
  await lesson.talkToEva.click();
  await talkOnce(talk);

  await expect(lesson.debriefStatus).toHaveText(
    'Still checking 1 of 1 answers. The list may change.',
  );
  await expect(lesson.mainFixes).toBeVisible();
  await lesson.debriefNext.click();

  await expect(lesson.step('Lock it in')).toHaveAttribute('aria-current', 'step');
  await expect(lesson.lockInWaiting).toBeVisible();
  await expect(lesson.lockInEmpty).toHaveCount(0);
  await expect(lockIn.heading).toHaveCount(0);
});

test('Lock it in says so when the Debrief leaves nothing to lock in', async ({
  app,
  talk,
  lesson,
  lockIn,
  tauri,
}) => {
  prepareConversation(tauri);
  await app.open();
  await lesson.startLesson.click();
  await lesson.talkToEva.click();
  await talkOnce(talk);
  await tauri.coaching.checkEveryAnswer();
  await expect(lesson.debrief).toContainText('Nothing to fix today');
  await lesson.debriefNext.click();

  await expect(lesson.lockInEmpty).toBeVisible();
  await expect(lockIn.heading).toHaveCount(0);
  await lesson.page.getByRole('button', { name: 'Next', exact: true }).click();
  await expect(lesson.step('Say it again')).toHaveAttribute('aria-current', 'step');
});

test('the lesson Debrief shows which phrases of the day were used and the sentence they were in', async ({
  app,
  talk,
  lesson,
  tauri,
}) => {
  prepareConversation(tauri);
  tauri.lesson.usingPhrases(lessonPhrases);
  await app.open();
  await lesson.startLesson.click();
  await lesson.talkToEva.click();
  await talkOnce(talk);

  await expect(lesson.phrasesUsed).toContainText('Phrases of the day · 2 of 3 used');
  const [kept, missed, came] = lessonPhrases;
  await expect(lesson.usedPhrase(kept.phrase)).toContainText(kept.inConversation ?? '');
  await expect(lesson.usedPhrase(missed.phrase)).toContainText('Not used this time');
  await expect(lesson.usedPhrase(came.phrase)).toContainText(came.inConversation ?? '');
  await expect(lesson.debriefNext).toBeEnabled();
});

test('the lesson Debrief leaves the phrases out on a day without them', async ({
  app,
  talk,
  lesson,
  tauri,
}) => {
  prepareConversation(tauri);
  await app.open();
  await lesson.startLesson.click();
  await lesson.talkToEva.click();
  await talkOnce(talk);

  await expect(lesson.debrief).toBeVisible();
  await expect(lesson.phrasesUsed).toHaveCount(0);
});
