import { debriefConversation, forTwoYears } from '../data/debrief';
import { lockInItems } from '../data/lock-in';
import { wrapupSummary } from '../data/wrapup';
import { expect, test } from '../fixtures';
import type { FakeBackend } from '../fixtures/tauri';
import type { App } from '../pages/app';
import type { LockInPage } from '../pages/lock-in-page';
import type { StartPage } from '../pages/start-page';
import type { TalkPage } from '../pages/talk-page';
import type { WrapupPage } from '../pages/wrapup-page';

const FOCUS_RULE = {
  rule_key: 'subject_verb_agreement',
  title: 'Subject-verb agreement',
  summary: 'The verb agrees with its subject in number and person.',
  in_session: 2,
  open: 2,
  came_back: false,
} as const;

const [first, second, third] = lockInItems;
const GAP_WORDS: Record<number, string> = { 11: 'goes', 12: 'does', 13: 'at' };

type Screens = {
  app: App;
  start: StartPage;
  talk: TalkPage;
  wrapup: WrapupPage;
  tauri: FakeBackend;
};

async function openSummary({ app, start, talk, wrapup, tauri }: Screens) {
  const { session, dialogue } = debriefConversation(undefined, [], [], FOCUS_RULE);
  tauri.coaching.available();
  tauri.speech.grantMicrophone();
  tauri.lockIn.offering();
  tauri.session.withOpenSession(session, dialogue);
  tauri.wrapup.finishingWith(wrapupSummary());
  await app.open();
  await start.continueSession();
  await talk.finish();
  await expect(wrapup.review(1)).toBeVisible();
  await wrapup.take(forTwoYears.phrase).click();
  await wrapup.next();
  await wrapup.next();
  await wrapup.next();
  await expect(wrapup.summary).toBeVisible();
}

async function roundOneAllRight(lockIn: LockInPage) {
  for (const item of lockInItems) {
    await lockIn.choose(item.corrected);
    await expect(lockIn.right).toBeVisible();
    await lockIn.next.click();
  }
}

async function playRound(lockIn: LockInPage, round: number) {
  for (const item of lockInItems) {
    if (round === 1) await lockIn.choose(item.corrected);
    if (round === 2) await lockIn.fillGap(GAP_WORDS[item.mistake_id]);
    if (round === 3) await lockIn.write(item.corrected);
    if (round === 4) await lockIn.sayIt();
    await expect(lockIn.right).toBeVisible();
    await lockIn.next.click();
  }
}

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
    'Four short rounds on each: pick the right version, fill the gap, write it, say it.',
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
  await expect(lockIn.position('Choose · round 1 of 4 · 1 of 3')).toBeVisible();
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

  await expect(lockIn.position('Choose · round 1 of 4 · 4 of 4')).toBeVisible();
  await expect(lockIn.onceMore).toBeVisible();
  await expect(lockIn.card('Choose')).toContainText(`Eva asked: ${second.question}`);
  await lockIn.choose(second.corrected);
  await expect(lockIn.card('Choose')).toContainText('That matches the version to keep.');
  await lockIn.next.click();

  await expect(lockIn.position('Fill the gap · round 2 of 4 · 1 of 3')).toBeVisible();
  await expect(lockIn.card('Fill the gap')).toContainText(
    `In the conversation you said: “${first.said}”`,
  );

  await lockIn.finishLater.click();
  await expect(wrapup.summary).toBeVisible();
  await expect(wrapup.summary).toContainText('Lock in 3 mistakes · round 2 of 4');
  await expect(wrapup.lockItIn).toHaveCount(0);
  await wrapup.continueLockIn.click();

  await expect(lockIn.position('Fill the gap · round 2 of 4 · 1 of 3')).toBeVisible();
  const answers = await tauri.calls('answer_lock_in');
  expect(answers.map((call) => call.args)).toEqual([
    { lockInId: 5, answer: first.corrected, input: 'typed' },
    { lockInId: 5, answer: second.said, input: 'typed' },
    { lockInId: 5, answer: third.corrected, input: 'typed' },
    { lockInId: 5, answer: second.corrected, input: 'typed' },
  ]);
});

test('four rounds end in a summary and Done returns to the Debrief with the lock-in done', async ({
  app,
  start,
  talk,
  wrapup,
  lockIn,
  tauri,
}) => {
  await openSummary({ app, start, talk, wrapup, tauri });
  await wrapup.lockItIn.click();

  await roundOneAllRight(lockIn);
  await expect(lockIn.position('Fill the gap · round 2 of 4 · 1 of 3')).toBeVisible();
  await playRound(lockIn, 2);
  await expect(lockIn.position('Write it · round 3 of 4 · 1 of 3')).toBeVisible();
  await playRound(lockIn, 3);
  await expect(lockIn.position('Say it · round 4 of 4 · 1 of 3')).toBeVisible();
  await playRound(lockIn, 4);

  await expect(lockIn.summary).toContainText('Locked in. They come back tomorrow.');
  await expect(lockIn.summary).toContainText(first.said);
  await expect(lockIn.summary).toContainText('Moves to step 4 of 4 in Mistakes · back tomorrow');
  await expect(lockIn.summary.getByRole('listitem')).toHaveCount(3);
  await expect(lockIn.summary.getByRole('img', { name: /right on the first try/ })).toHaveCount(12);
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
  await roundOneAllRight(lockIn);
  await playRound(lockIn, 2);
  await expect(lockIn.position('Write it · round 3 of 4 · 1 of 3')).toBeVisible();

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
