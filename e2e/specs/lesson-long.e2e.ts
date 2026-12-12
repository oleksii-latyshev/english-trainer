import { phrases } from '../data/daily-phrases';
import { modelAnswerQuestion, shadowTakeMissingWord, shadowTakes } from '../data/model-answer';
import { SAID_ALL } from '../data/work-writing';
import { expect, test } from '../fixtures';
import { phrasesOfTheDay } from './lesson-flow';

const CHAIN_TIMEOUT_MS = 90_000;
const LONG = 'Long · about 1 hour';

test('the length choice is remembered on the card and the lesson starts with it', async ({
  app,
  lesson,
  tauri,
}) => {
  tauri.modelAnswer.ready();
  await app.open();
  await expect(lesson.card).toContainText('Lesson of the day · 30–45 min');
  await expect(lesson.lengthOption('Standard · 30–45 min')).toHaveAttribute('aria-pressed', 'true');

  await lesson.lengthOption(LONG).click();
  await expect(lesson.card).toContainText('Lesson of the day · about an hour');
  await expect(lesson.card).toContainText('Eva’s example to shadow');

  await app.reload();
  await expect(lesson.lengthOption(LONG)).toHaveAttribute('aria-pressed', 'true');
  await expect(lesson.card).toContainText('Lesson of the day · about an hour');

  await lesson.startLesson.click();
  expect((await tauri.calls('start_lesson')).map((call) => call.args)).toEqual([
    { length: 'long' },
  ]);
  await expect(lesson.lengthOption(LONG)).toHaveCount(0);
  await lesson.finishLater.click();
  await expect(lesson.card).toContainText('Lesson of the day · step 3 of 9');
  await expect(lesson.card).toContainText('Long · Next: Listen');
});

test('a long lesson listens to Eva before Talk and writes after Say it again', async ({
  app,
  lesson,
  listen,
  writeForWork,
  tauri,
}) => {
  test.setTimeout(CHAIN_TIMEOUT_MS);
  tauri.speech.grantMicrophone();
  tauri.modelAnswer.ready();
  tauri.dailyPhrases.withPhrases(phrases);
  tauri.workWriting.hearing(shadowTakeMissingWord, ...shadowTakes, ...SAID_ALL);
  await app.open();
  await lesson.lengthOption(LONG).click();
  await lesson.startLesson.click();

  await expect(lesson.step('Phrases')).toHaveAttribute('aria-current', 'step');
  await expect.poll(async () => (await tauri.calls('prepare_model_answer')).length).toBe(1);
  await phrasesOfTheDay(lesson);

  await expect(lesson.step('Listen')).toHaveAttribute('aria-current', 'step');
  await expect(listen.heading).toBeVisible();
  await expect(listen.listen).toContainText(modelAnswerQuestion);

  await expect(listen.hiddenNote).toBeVisible();
  const { speechRequests } = await tauri.speech.counts();
  await listen.play.click();
  await expect
    .poll(async () => (await tauri.speech.counts()).speechRequests)
    .toBeGreaterThan(speechRequests);
  await listen.showText.click();
  await expect(listen.listen.locator('mark[data-phrase]').first()).toContainText('Kanban board');
  await expect(listen.hiddenNote).toHaveCount(0);
  await listen.hideText.click();
  await listen.catchPhrases.click();

  await listen.gap(1).fill('kanban board');
  await listen.gap(2).fill('in addition');
  await listen.check.click();
  await expect(listen.caught('Kanban board')).toBeVisible();
  await expect(listen.catchStage).toContainText(
    'Gap 2: you wrote “in addition”. Eva said “On top of that”.',
  );
  await listen.nextShadow.click();

  await expect(listen.shadow).toContainText('Sentence 1 of 4');
  await listen.say();
  await expect(listen.take).toContainText('7 of 8 words');
  await expect(listen.take).toContainText(`You said: “${shadowTakeMissingWord}”`);
  await listen.again.click();
  await listen.say();
  await expect(listen.take).toContainText('8 of 8 words');
  await listen.nextSentence.click();
  for (const position of [2, 3]) {
    await expect(listen.shadow).toContainText(`Sentence ${position} of 4`);
    await listen.say();
    await expect(listen.take).toContainText('of');
    await listen.nextSentence.click();
  }
  await expect(listen.shadow).toContainText('Sentence 4 of 4');
  await listen.say();
  await listen.finishShadowing.click();

  await expect(lesson.step('Talk')).toHaveAttribute('aria-current', 'step');
  await expect(lesson.step('Listen')).toContainText('done');
  expect((await tauri.calls('complete_lesson_step')).map((call) => call.args.step)).toEqual([
    'phrases',
    'listen',
  ]);
  await lesson.skipStep.click();
  await expect(lesson.step('Say it again')).toHaveAttribute('aria-current', 'step');
  await lesson.skipStep.click();

  await expect(lesson.step('Write')).toHaveAttribute('aria-current', 'step');
  await expect(writeForWork.lessonHeading).toBeVisible();
  await expect(
    writeForWork.page.getByText('The same phrases, in a message to your team.'),
  ).toBeVisible();
  await writeForWork.kind('Slack reply').click();
  await writeForWork.message.fill('Hi Maria, we track the work on our Kanban board.');
  await expect(writeForWork.tick('Kanban board')).toHaveAttribute('data-written', 'true');
  await expect(writeForWork.tick('on top of that')).toHaveAttribute('data-written', 'false');
  await writeForWork.message.fill(
    'Hi Maria, we track the work on our Kanban board. On top of that, QA found one failing test.',
  );
  await expect(writeForWork.tick('on top of that')).toHaveAttribute('data-written', 'true');
  await writeForWork.checkButton.click();
  await expect(writeForWork.feedback).toBeVisible();
  await writeForWork.sayIt.click();
  for (const part of ['Part 1 of 3', 'Part 2 of 3']) {
    await expect(writeForWork.part(part)).toBeVisible();
    await writeForWork.speakPart();
    await writeForWork.nextPart.click();
  }
  await writeForWork.speakPart();
  await writeForWork.finish.click();
  await expect(writeForWork.summary).toBeVisible();
  await writeForWork.next.click();

  await expect(lesson.result).toContainText('Lesson done');
  await expect(lesson.result).toContainText('3 of 5 steps today.');
  await expect(lesson.row('Listen')).toContainText('1 of 2 phrases caught · 4 sentences shadowed');
  await expect(lesson.row('Talk')).toContainText('Skipped');
  await expect(lesson.row('Say it again')).toContainText('Skipped');
  await expect(lesson.row('Write')).toContainText('Done');
});

test('Listen says Eva’s example is not ready, never waits, and the result says so', async ({
  app,
  lesson,
  listen,
  tauri,
}) => {
  tauri.modelAnswer.stillWriting();
  await app.open();
  await lesson.lengthOption(LONG).click();
  await lesson.startLesson.click();

  await expect(lesson.step('Listen')).toHaveAttribute('aria-current', 'step');
  await expect(listen.notReady).toContainText('Eva’s example isn’t ready');
  await expect(listen.notReady).toContainText(
    'She’s still writing it. Let’s go straight to Talk; the phrases of the day are pinned there.',
  );
  await listen.nextTalk.click();
  await expect(lesson.step('Talk')).toHaveAttribute('aria-current', 'step');
  await expect(lesson.step('Listen')).toContainText('skipped');
  expect((await tauri.calls('skip_lesson_step')).map((call) => call.args.step)).toEqual(['listen']);

  await lesson.skipStep.click();
  await lesson.skipStep.click();
  await lesson.skipStep.click();
  await expect(lesson.row('Listen')).toContainText('Not ready today');
  await expect(lesson.row('Write')).toContainText('Skipped');
});

test('Listen names the reason when Eva could not write the example', async ({
  app,
  lesson,
  listen,
  tauri,
}) => {
  tauri.modelAnswer.failedWith('signed_out');
  await app.open();
  await lesson.lengthOption(LONG).click();
  await lesson.startLesson.click();

  await expect(listen.notReady).toContainText('Claude Code is not signed in');
  await expect(listen.nextTalk).toBeEnabled();
});
