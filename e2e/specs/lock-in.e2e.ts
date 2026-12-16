import { forTwoYears } from '../data/debrief';
import { lockInItems } from '../data/lock-in';
import { expect, test } from '../fixtures';
import { openSummary, playRound, roundOneAllRight, skipFixRound } from './lock-in-flow';

const [first, second, third] = lockInItems;

test('the Debrief summary offers Lock it in with the previews and the cheat sheet, not Practise this rule', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  await openSummary({ app, start, talk, wrapup, tauri });

  await expect(wrapup.summary).toContainText('Now make it stick.');
  await expect(wrapup.summary).toContainText('Lock in 3 mistakes · ~3 min');
  await expect(wrapup.summary).toContainText('Rehearse 5 phrases');
  await expect(wrapup.summary).toContainText('Eva brings it back tomorrow');
  await expect(wrapup.summary).toContainText('Lock in today’s mistakes');
  await expect(wrapup.summary).toContainText(
    'Five short rounds on each: fix it yourself, pick the right version, fill the gap, write it, say it.',
  );
  await expect(wrapup.summary).toContainText(first.said);
  await expect(wrapup.summary).toContainText(third.corrected);
  await expect(wrapup.summary).toContainText('Look at these first. They make the rounds easy.');
  await expect(wrapup.summary).toContainText(first.rule_summary);
  await expect(wrapup.summary).toContainText(`— not “${first.said}”`);
  await expect(wrapup.summary).toContainText(first.explanation);
  await expect(wrapup.summary).toContainText(first.contrast[1].sentence);
  await expect(wrapup.summary).toContainText(third.explanation);
  await expect(wrapup.summary).toContainText('Words to remember');
  await expect(wrapup.summary).toContainText('1 of 5 taken');
  await expect(wrapup.summary).toContainText(forTwoYears.meaning);
  await expect(wrapup.lockItIn).toBeVisible();
  await expect(wrapup.notNow).toBeVisible();
  await expect(wrapup.practiseRule).toHaveCount(0);
  await expect(wrapup.summary).not.toContainText('Rule to practise');
});

test('Not now keeps the mistakes in the queue and the card can come back', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  await openSummary({ app, start, talk, wrapup, tauri });
  await wrapup.notNow.click();

  await expect(wrapup.summary).toContainText('The mistakes stay in your Mistakes queue.');
  await expect(wrapup.lockItIn).toHaveCount(0);
  await expect(wrapup.practiseRule).toHaveCount(0);
});

test('a miss comes back at the end of its round and Finish later resumes with Continue', async ({
  app,
  start,
  talk,
  wrapup,
  lockIn,
  tauri,
}) => {
  await openSummary({ app, start, talk, wrapup, tauri });
  await wrapup.lockItIn.click();

  await expect(lockIn.heading).toBeVisible();
  await expect(lockIn.position('Fix it · round 1 of 5 · 1 of 3')).toBeVisible();
  await skipFixRound(lockIn);
  await expect(lockIn.position('Choose · round 2 of 5 · 1 of 3')).toBeVisible();
  await expect(lockIn.card('Choose')).toContainText(`Eva asked: ${first.question}`);
  await expect(lockIn.card('Choose')).not.toContainText('In the conversation you said');
  await expect(lockIn.card('Choose')).toContainText(first.context.before);
  await expect(lockIn.card('Choose')).toContainText(first.context.after);
  await expect(lockIn.blank).toBeVisible();

  await lockIn.choose(first.corrected);
  await expect(lockIn.right).toBeVisible();
  await expect(lockIn.hearIt).toBeVisible();
  await expect(lockIn.card('Choose')).toContainText(first.explanation);
  await expect(lockIn.card('Choose')).toContainText(first.contrast[0].sentence);
  await expect(lockIn.card('Choose')).toContainText(first.contrast[1].sentence);
  await lockIn.next.click();

  await lockIn.choose(second.said);
  await expect(lockIn.notQuite).toBeVisible();
  await expect(lockIn.comesBack).toBeVisible();
  await expect(lockIn.card('Choose')).toContainText(second.corrected);
  await lockIn.next.click();

  await lockIn.choose(third.corrected);
  await lockIn.next.click();

  await expect(lockIn.position('Choose · round 2 of 5 · 4 of 4')).toBeVisible();
  await expect(lockIn.onceMore).toBeVisible();
  await expect(lockIn.card('Choose')).toContainText(`Eva asked: ${second.question}`);
  await lockIn.choose(second.corrected);
  await expect(lockIn.card('Choose')).toContainText('That matches the version to keep.');
  await lockIn.next.click();

  await expect(lockIn.position('Fill the gap · round 3 of 5 · 1 of 3')).toBeVisible();
  await expect(lockIn.card('Fill the gap')).toContainText(
    `In the conversation you said: “${first.said}”`,
  );

  await lockIn.finishLater.click();
  await expect(wrapup.summary).toBeVisible();
  await expect(wrapup.summary).toContainText('Lock in 3 mistakes · round 3 of 5');
  await expect(wrapup.lockItIn).toHaveCount(0);
  await wrapup.continueLockIn.click();

  await expect(lockIn.position('Fill the gap · round 3 of 5 · 1 of 3')).toBeVisible();
  const answers = await tauri.calls('answer_lock_in');
  expect(await tauri.calls('show_lock_in_answer')).toHaveLength(3);
  expect(answers.map((call) => call.args)).toEqual([
    { lockInId: 5, answer: first.corrected, input: 'typed' },
    { lockInId: 5, answer: second.said, input: 'typed' },
    { lockInId: 5, answer: third.corrected, input: 'typed' },
    { lockInId: 5, answer: second.corrected, input: 'typed' },
  ]);
});

test('five rounds end in a summary and Done returns to the Debrief with the lock-in done', async ({
  app,
  start,
  talk,
  wrapup,
  lockIn,
  tauri,
}) => {
  await openSummary({ app, start, talk, wrapup, tauri });
  await wrapup.lockItIn.click();

  await skipFixRound(lockIn);
  await roundOneAllRight(lockIn);
  await expect(lockIn.position('Fill the gap · round 3 of 5 · 1 of 3')).toBeVisible();
  await playRound(lockIn, 2);
  await expect(lockIn.position('Write it · round 4 of 5 · 1 of 3')).toBeVisible();
  await playRound(lockIn, 3);
  await expect(lockIn.position('Say it · round 5 of 5 · 1 of 3')).toBeVisible();
  await playRound(lockIn, 4);

  await expect(lockIn.summary).toContainText('Locked in. They come back tomorrow.');
  await expect(lockIn.summary).toContainText(first.said);
  await expect(lockIn.summary).toContainText('Moves to step 4 of 4 in Mistakes · back tomorrow');
  await expect(lockIn.summary.getByRole('listitem')).toHaveCount(3);
  await expect(lockIn.summary.getByRole('img', { name: /right on the first try/ })).toHaveCount(12);
  await expect(lockIn.summary.getByRole('img', { name: /Fix it: needed another try/ })).toHaveCount(
    3,
  );
  await lockIn.done.click();

  await expect(wrapup.summary).toContainText('Locked in. They come back tomorrow.');
  await expect(wrapup.summary).toContainText('Locked in 3 mistakes');
  await expect(wrapup.lockItIn).toHaveCount(0);
  await expect(wrapup.continueLockIn).toHaveCount(0);
  await expect(wrapup.practiseRule).toHaveCount(0);
});

test('a missed Write it shows your own words with the wrong and missing ones marked', async ({
  app,
  start,
  talk,
  wrapup,
  lockIn,
  tauri,
}) => {
  await openSummary({ app, start, talk, wrapup, tauri });
  await wrapup.lockItIn.click();
  await skipFixRound(lockIn);
  await roundOneAllRight(lockIn);
  await playRound(lockIn, 2);
  await expect(lockIn.position('Write it · round 4 of 5 · 1 of 3')).toBeVisible();

  await lockIn.write(first.said);

  const card = lockIn.card('Write it');
  await expect(lockIn.notQuite).toBeVisible();
  await expect(card).toContainText('You wrote:');
  const typed = card.getByText('He go goes home after work.');
  await expect(typed.locator('s')).toHaveText('go');
  await expect(typed.locator('mark')).toHaveText('goes');
  await expect(card).toContainText(first.explanation);
  await expect(card).toContainText(first.contrast[1].sentence);
});

test('Say it shows the live transcript while speaking and Esc lets the learner say it again', async ({
  app,
  start,
  talk,
  wrapup,
  lockIn,
  tauri,
}) => {
  tauri.liveReview.withLiveTranscript();
  await openSummary({ app, start, talk, wrapup, tauri });
  await wrapup.lockItIn.click();
  await skipFixRound(lockIn);
  await roundOneAllRight(lockIn);
  await playRound(lockIn, 2);
  await playRound(lockIn, 3);
  await expect(lockIn.position('Say it · round 5 of 5 · 1 of 3')).toBeVisible();

  await lockIn.recordAnswer.click();
  await expect(lockIn.liveTranscript).toContainText('A provisional suggestion', {
    timeout: 10_000,
  });
  await lockIn.cancelWithEscape();
  await expect(lockIn.recordAnswer).toBeEnabled();
  await expect(lockIn.liveTranscript).toHaveCount(0);
  const spoken = await tauri.calls('answer_lock_in');
  expect(spoken.filter((call) => call.args.input === 'spoken')).toHaveLength(0);

  await lockIn.sayIt();
  await expect(lockIn.right).toBeVisible();
});
