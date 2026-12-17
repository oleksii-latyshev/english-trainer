import { phrases } from '../data/daily-phrases';
import { fixItems, heardAgain, lessonPhrases, onTargetPace, slowPace } from '../data/lesson';
import { lockInItems } from '../data/lock-in';
import { retellTranscripts } from '../data/retell';
import { expect, test } from '../fixtures';
import type { App } from '../pages/app';
import type { LessonPage } from '../pages/lesson-page';
import type { RetellPage } from '../pages/retell-page';
import { phrasesOfTheDay, prepareConversation, talkOnce } from './lesson-flow';
import { playRound, skipFixRound } from './lock-in-flow';

const CHAIN_TIMEOUT_MS = 90_000;
const SHORT_ROUND_MS = [120_000, 90_000, 60_000];
const SHORT_COUNTDOWN = ['2:00', '1:30', '1:00'];
const SPEECH_DETECTION_BUFFER_MS = 600;

async function fixYesterday(lesson: LessonPage) {
  await lesson.fix(fixItems[0].corrected);
  await expect(lesson.fixCard).toContainText('You fixed it yourself.');
  await lesson.sayItAloud();
  await expect(lesson.fixCard).toContainText('You said it: “Um, I went to the sea.”');
  await lesson.fixNext.click();
  await lesson.fixShowMe.click();
  await expect(lesson.fixCard).toContainText('Here is the version to keep.');
  await lesson.fixNext.click();
}

async function tellRounds(app: App, retell: RetellPage) {
  for (const [index, limitMs] of SHORT_ROUND_MS.entries()) {
    await expect(retell.roundHeading(index + 1)).toBeVisible();
    await expect(retell.timer).toHaveText(SHORT_COUNTDOWN[index]);
    await retell.page.waitForTimeout(SPEECH_DETECTION_BUFFER_MS);
    await app.advanceClock(limitMs);
  }
}

test('one button runs Fix yesterday, talk, Debrief, Lock it in, say it again and the result', async ({
  app,
  start,
  talk,
  lesson,
  lockIn,
  retell,
  tauri,
}) => {
  test.setTimeout(CHAIN_TIMEOUT_MS);
  prepareConversation(tauri);
  tauri.lesson
    .withFixItems(fixItems)
    .hearingAgain(heardAgain)
    .pacing(slowPace)
    .usingPhrases(lessonPhrases);
  tauri.dailyPhrases.withPhrases(phrases);
  tauri.lockIn.offering();
  tauri.retell.withTranscripts([
    'Um, I went to the sea.',
    ...lockInItems.map((item) => item.corrected),
    ...retellTranscripts,
  ]);
  await app.useFakeClock();
  await app.open();
  await expect(lesson.card).toContainText('Lesson of the day · 30–45 min');
  await lesson.startLesson.click();

  await expect(lesson.step('Fix yesterday')).toHaveAttribute('aria-current', 'step');
  await fixYesterday(lesson);

  await expect(lesson.step('Phrases')).toHaveAttribute('aria-current', 'step');
  await expect(lesson.step('Fix yesterday')).toContainText('done');
  await phrasesOfTheDay(lesson);

  await expect(lesson.step('Talk')).toHaveAttribute('aria-current', 'step');
  await expect(lesson.step('Phrases')).toContainText('done');
  await lesson.startTalk.click();
  await talkOnce(talk);

  await expect(lesson.step('Debrief')).toHaveAttribute('aria-current', 'step');
  await tauri.coaching.checkEveryAnswer();
  const completed = (await tauri.calls('complete_lesson_step')).map((call) => call.args.step);
  expect(completed).toEqual(['fix_yesterday', 'phrases', 'talk']);
  await expect(lesson.mainFixes).toBeVisible();
  await expect(lesson.phrasesUsed).toContainText('Phrases of the day · 2 of 3 used');
  await lesson.debriefLockIn.click();

  await expect(lockIn.heading).toBeVisible();
  await skipFixRound(lockIn);
  for (const round of [1, 2, 3, 4]) await playRound(lockIn, round);
  await expect(lockIn.summary).toBeVisible();
  await lockIn.done.click();

  await expect(lesson.step('Say it again')).toHaveAttribute('aria-current', 'step');
  await expect(lesson.retellHeading).toBeVisible();
  await expect(lesson.retellPrompt).toContainText('What is one tool that makes your work easier?');
  await expect(lesson.retellPrompt).toContainText('From today’s conversation');
  await expect(lesson.retellPrompt).toContainText(
    '2:00, then 1:30, then 1:00. Your pace is 87 words a minute, target 120.',
  );
  await expect(lesson.retellPrompt).toContainText(
    'Use the fixes from Lock it in and today’s phrases: keep track of, sort out, come up with.',
  );
  await expect(lesson.retellPrompt.getByRole('button', { name: 'Another prompt' })).toHaveCount(0);
  await lesson.beginRound.click();
  await tellRounds(app, retell);

  await expect(lesson.retellResult).toBeVisible();
  await lesson.retellNext.click();

  await expect(lesson.result).toContainText('Lesson done');
  await expect(lesson.result).toContainText('6 of 6 steps today.');
  await expect(lesson.row('Say it again')).toContainText('121 words a minute · target 120');
  await expect(lesson.row('Lock it in')).toContainText('Done');
  await expect(lesson.openDebrief).toBeVisible();
  await expect(lesson.beforeAndAfter).toContainText('87 → 121 words a minute · target 120');
  await expect(lesson.heardFix(fixItems[0].corrected)).toContainText('Kept the fix');
  await expect(lesson.heardFix(fixItems[0].corrected)).toHaveAttribute('data-heard', 'kept');
  await expect(lesson.heardFix(fixItems[1].corrected)).toContainText('Came back');
  await expect(lesson.heardFix(fixItems[1].corrected)).toHaveAttribute('data-heard', 'came_back');
  const [both, newOne, onlyBefore] = lessonPhrases;
  await expect(lesson.phraseAgain(both.phrase)).toContainText('Used both times');
  await expect(lesson.phraseAgain(both.phrase)).toContainText(both.inSayAgain ?? '');
  await expect(lesson.phraseAgain(newOne.phrase)).toContainText('New in Say it again');
  await expect(lesson.phraseAgain(onlyBefore.phrase)).toContainText('Only in the conversation');
  await expect(lesson.backTomorrow).toContainText(fixItems[0].corrected);
  await expect(lesson.backTomorrow).toContainText(fixItems[1].corrected);
  await expect(lesson.backTomorrow).toContainText('Came back today');
  const [retelling] = await tauri.calls('finish_retelling');
  expect((retelling.args.rounds as unknown[]).length).toBe(3);

  await lesson.resultDone.click();
  await expect(start.heading).toBeVisible();
  await expect(lesson.card).toContainText('Today’s lesson is done');
  await expect(lesson.seeResult).toBeVisible();
});

test('skipping moves on, and skipping Talk leaves nothing to debrief or lock in', async ({
  app,
  lesson,
  tauri,
}) => {
  tauri.lesson.withFixItems(fixItems).pacing(onTargetPace);
  await app.open();
  await lesson.startLesson.click();

  await lesson.skipStep.click();
  await expect(lesson.step('Talk')).toHaveAttribute('aria-current', 'step');
  await expect(lesson.step('Fix yesterday')).toContainText('skipped');

  await lesson.skipStep.click();
  await expect(lesson.step('Say it again')).toHaveAttribute('aria-current', 'step');
  await expect(lesson.step('Debrief')).toContainText('skipped');
  await expect(lesson.step('Lock it in')).toContainText('skipped');
  await expect(lesson.retellPrompt).toContainText('One round of 2:00.');
  await expect(lesson.retellPrompt).toContainText('A fresh prompt');

  await lesson.skipStep.click();
  await expect(lesson.result).toContainText('Lesson done');
  await expect(lesson.result).toContainText('0 of 3 steps today.');
  await expect(lesson.row('Fix yesterday')).toContainText('Skipped');
  await expect(lesson.row('Phrases')).toContainText('No phrases today');
  await expect(lesson.row('Talk')).toContainText('Skipped');
  await expect(lesson.row('Debrief')).toContainText('No conversation today');
  await expect(lesson.row('Lock it in')).toContainText('No conversation today');
  await expect(lesson.row('Say it again')).toContainText('Skipped');
});

test('a lesson with nothing to fix starts at Talk and says why', async ({ app, lesson, tauri }) => {
  await app.open();
  await lesson.startLesson.click();

  await expect(lesson.step('Talk')).toHaveAttribute('aria-current', 'step');
  await expect(lesson.step('Fix yesterday')).toContainText('skipped');
  await expect(lesson.talkStep).toContainText(
    'Nothing from earlier days needs fixing, so the lesson starts here.',
  );
  expect(await tauri.calls('start_fix_yesterday')).toHaveLength(0);
  await lesson.skipStep.click();
  await lesson.skipStep.click();
  await expect(lesson.row('Fix yesterday')).toContainText('Nothing due');
});

test('Fix yesterday checks the own sentence locally and moves on after saying it aloud', async ({
  app,
  lesson,
  tauri,
}) => {
  tauri.speech.grantMicrophone();
  tauri.retell.withTranscripts(['I go to the sea.']);
  tauri.lesson.withFixItems(fixItems);
  await app.open();
  await lesson.startLesson.click();

  await expect(lesson.fixCard).toContainText('Fix yesterday · 1 of 2');
  await expect(lesson.fixCard).toContainText('Eva asked: What did you do last weekend?');
  await expect(lesson.fixCard).toContainText(fixItems[0].hint.line);
  await expect(lesson.fixField).toHaveValue(fixItems[0].said);
  await lesson.fix('I have gone to the sea.');
  await expect(lesson.fixCard).toContainText('Not quite — here is the version to keep.');
  await expect(lesson.fixCard).toContainText(fixItems[0].explanation);
  const original = lesson.fixCard.locator('p', { hasText: fixItems[0].said });
  await expect(lesson.fixCard).toContainText('In the conversation you said:');
  await expect(original.locator('s')).toHaveText('have');
  await expect(lesson.fixCheck).toHaveCount(0);
  await lesson.sayItAloud();
  await expect(lesson.fixCard).toContainText('You said: “I go to the sea.”');
  await expect(original.locator('s')).toHaveText('have');
  await lesson.fixNext.click();

  await expect(lesson.fixCard).toContainText('Fix yesterday · 2 of 2');
  await lesson.fix(fixItems[1].corrected);
  await expect(lesson.fixCard).toContainText('You fixed it yourself.');
  await expect(lesson.fixCard.locator('p', { hasText: fixItems[1].said }).locator('s')).toHaveText(
    'the',
  );
  await expect(lesson.fixCard).toContainText('Moves to step 2 of 4 in Mistakes');
  await lesson.fixNext.click();

  await expect(lesson.step('Talk')).toHaveAttribute('aria-current', 'step');
  const said = (await tauri.calls('say_fix_yesterday')).map((call) => call.args);
  expect(said).toEqual([
    { position: 0, transcript: 'I go to the sea.' },
    { position: 1, transcript: null },
  ]);
});

test('Finish later leaves the lesson and Continue returns to the same step', async ({
  app,
  start,
  lesson,
}) => {
  await app.open();
  await lesson.startLesson.click();
  await expect(lesson.talkStep).toBeVisible();

  await lesson.finishLater.click();
  await expect(start.heading).toBeVisible();
  await expect(lesson.card).toContainText('Lesson of the day · step 3 of 7');
  await expect(lesson.card).toContainText('Next: Talk');
  await lesson.continueLesson.click();
  await expect(lesson.talkStep).toBeVisible();

  await lesson.skipStep.click();
  await expect(lesson.retellHeading).toBeVisible();
  await lesson.finishLater.click();
  await expect(lesson.card).toContainText('Lesson of the day · step 6 of 7');
  await expect(lesson.card).toContainText('Next: Say it again');
  await lesson.continueLesson.click();
  await expect(lesson.retellHeading).toBeVisible();
  await expect(lesson.step('Say it again')).toHaveAttribute('aria-current', 'step');
});

test('a pace on target asks for one round of two minutes', async ({
  app,
  lesson,
  retell,
  tauri,
}) => {
  tauri.speech.grantMicrophone();
  tauri.retell.withTranscripts(retellTranscripts);
  tauri.lesson.pacing(onTargetPace);
  await app.useFakeClock();
  await app.open();
  await lesson.startLesson.click();
  await lesson.skipStep.click();
  await lesson.beginRound.click();

  await expect(retell.timer).toHaveText('2:00');
  await retell.page.waitForTimeout(SPEECH_DETECTION_BUFFER_MS);
  await app.advanceClock(SHORT_ROUND_MS[0]);

  await expect(lesson.retellResult).toBeVisible();
  const [retelling] = await tauri.calls('finish_retelling');
  expect((retelling.args.rounds as unknown[]).length).toBe(1);
  expect(await tauri.calls('complete_lesson_step')).toContainEqual(
    expect.objectContaining({ args: { step: 'retell', sessionId: 41, wordsPerMinute: 121 } }),
  );
});
