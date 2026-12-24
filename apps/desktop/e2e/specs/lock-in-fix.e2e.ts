import { lockInItems } from '../data/lock-in';
import { expect, test } from '../fixtures';
import { openSummary, playRound, roundOneAllRight } from './lock-in-flow';

const [first, second, third] = lockInItems;

test('Fix it shows your own sentence with the wrong part marked and a hint without the answer', async ({
  app,
  start,
  talk,
  wrapup,
  lockIn,
  tauri,
}) => {
  await openSummary({ app, start, talk, wrapup, tauri });
  await wrapup.lockItIn.click();

  const card = lockIn.card('Fix it');
  await expect(card).toContainText(`Eva asked: ${first.question}`);
  await expect(card).toContainText('Change the marked part. Type it or say it.');
  await expect(card).toContainText(first.context.before);
  await expect(card.locator('mark')).toHaveText('go');
  await expect(card).toContainText('Agreement');
  await expect(card).toContainText(first.hint.line);
  await expect(card).not.toContainText(first.corrected);
  await expect(lockIn.writeField).toHaveValue(first.said);
  await expect(lockIn.showMe).toBeVisible();
  await expect(lockIn.sayFixButton).toBeVisible();
});

test('a correct first-try fix counts as a stronger pass and shows a fifth dot', async ({
  app,
  start,
  talk,
  wrapup,
  lockIn,
  tauri,
}) => {
  tauri.speech.grantMicrophone();
  await openSummary({ app, start, talk, wrapup, tauri });
  await wrapup.lockItIn.click();

  await lockIn.fix(first.corrected);
  await expect(lockIn.fixed).toBeVisible();
  await expect(lockIn.card('Fix it')).toContainText(first.explanation);
  await expect(lockIn.card('Fix it')).toContainText(first.contrast[1].sentence);
  await lockIn.next.click();

  await lockIn.sayFix();
  await expect(lockIn.heardField).toHaveValue(second.corrected);
  await lockIn.check.click();
  await expect(lockIn.fixed).toBeVisible();
  await lockIn.next.click();

  await lockIn.showMe.click();
  await expect(lockIn.shownNote).toBeVisible();
  await expect(lockIn.card('Fix it')).toContainText(third.corrected);
  await expect(lockIn.card('Fix it')).not.toContainText('You wrote:');
  await lockIn.next.click();

  await expect(lockIn.position('Choose · round 2 of 5 · 1 of 3')).toBeVisible();
  await roundOneAllRight(lockIn);
  await playRound(lockIn, 2);
  await playRound(lockIn, 3);
  await playRound(lockIn, 4);

  await expect(
    lockIn.summary.getByRole('img', { name: /Fix it: right on the first try/ }),
  ).toHaveCount(2);
  await expect(lockIn.summary.getByRole('img', { name: /Fix it: needed another try/ })).toHaveCount(
    1,
  );
  await expect(lockIn.summary.getByRole('img', { name: /right on the first try/ })).toHaveCount(14);
  const answers = await tauri.calls('answer_lock_in');
  expect(answers.slice(0, 2).map((call) => call.args)).toEqual([
    { lockInId: 5, answer: first.corrected, input: 'typed' },
    { lockInId: 5, answer: second.corrected, input: 'spoken' },
  ]);
  expect(await tauri.calls('show_lock_in_answer')).toHaveLength(1);
});

test('a missed fix shows what you typed against the version to keep and has no second try', async ({
  app,
  start,
  talk,
  wrapup,
  lockIn,
  tauri,
}) => {
  await openSummary({ app, start, talk, wrapup, tauri });
  await wrapup.lockItIn.click();

  await lockIn.fix('He going home after work.');

  const card = lockIn.card('Fix it');
  await expect(lockIn.notQuite).toBeVisible();
  await expect(card).toContainText('You wrote:');
  const typed = card.getByText('He going goes home after work.');
  await expect(typed.locator('s')).toHaveText('going');
  await expect(typed.locator('mark')).toHaveText('goes');
  await expect(card).toContainText(first.explanation);
  await expect(lockIn.comesBack).toHaveCount(0);
  await lockIn.next.click();

  await expect(lockIn.card('Fix it')).toContainText(`Eva asked: ${second.question}`);
  await expect(lockIn.position('Fix it · round 1 of 5 · 2 of 3')).toBeVisible();
  await expect(lockIn.onceMore).toHaveCount(0);
});
