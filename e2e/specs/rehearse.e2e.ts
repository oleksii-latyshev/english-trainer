import { debriefConversation, forTwoYears } from '../data/debrief';
import { lockInItems } from '../data/lock-in';
import {
  DRILL_SESSION_ID,
  drillItems,
  SAID_FIRST,
  SAID_SECOND_MISS,
  SAID_SECOND_RETRY,
  SAID_THIRD,
} from '../data/phrase-drill';
import { wrapupSummary } from '../data/wrapup';
import { expect, test } from '../fixtures';

const FOCUS_RULE = {
  rule_key: 'subject_verb_agreement',
  title: 'Subject-verb agreement',
  summary: 'The verb agrees with its subject in number and person.',
  in_session: 2,
  open: 2,
  came_back: false,
} as const;

const GAP_WORDS: Record<number, string> = { 11: 'goes', 12: 'does', 13: 'at' };

const [rollOut, standOut, keepTrack] = drillItems;

test('the Start tile drills each phrase in three steps, brings misses back once and ends with a summary', async ({
  app,
  start,
  rehearse,
  tauri,
}) => {
  test.setTimeout(90_000);
  tauri.speech.grantMicrophone();
  tauri.phraseDrill
    .withDrill()
    .hearing(SAID_FIRST, SAID_SECOND_MISS, SAID_THIRD, SAID_SECOND_RETRY);
  await app.open();
  await expect(start.rehearse).toBeVisible();
  await start.openRehearse();

  await expect(rehearse.heading).toBeVisible();
  await expect(rehearse.position('Phrase 1 of 3 · Learn it')).toBeVisible();
  const learn = rehearse.step('Learn it');
  await expect(learn).toContainText(rollOut?.phrase ?? '');
  await expect(learn).toContainText(`Перевод: ${rollOut?.phrase}`);
  await expect(learn).toContainText(`In your answer you said “${rollOut?.said}”`);
  await expect(learn).toContainText('What it means');
  await expect(learn).toContainText('Use it when');
  await expect(learn).toContainText('Not when');
  await expect(learn).toContainText('In other sentences');
  await expect(learn.getByRole('button', { name: 'Hear this sentence' })).toHaveCount(2);
  await rehearse.gotIt.click();

  await expect(rehearse.position('Phrase 1 of 3 · Fill it in')).toBeVisible();
  await expect(rehearse.step('Fill it in')).toContainText(
    'Type the phrase that fits. Change its form if the sentence needs it.',
  );
  await rehearse.fillIn('rolled a fix');
  await expect(rehearse.result).toContainText('Not quite. “out” is missing.');
  await expect(rehearse.result).toContainText('This one comes back once more at the end.');
  await rehearse.next.click();

  await expect(rehearse.position('Phrase 1 of 3 · Say it')).toBeVisible();
  await expect(rehearse.eva).toContainText(rollOut?.question ?? '');
  await expect(rehearse.hearQuestionAgain).toBeVisible();
  await rehearse.sayIt();
  await expect(rehearse.result).toContainText('You used it.');
  await rehearse.next.click();

  await expect(rehearse.position('Phrase 2 of 3 · Learn it')).toBeVisible();
  await rehearse.gotIt.click();
  await rehearse.fillIn('stood out');
  await expect(rehearse.result).toContainText('Right.');
  await rehearse.next.click();
  await rehearse.sayIt();
  await expect(rehearse.result).toContainText('Not quite. “out” is missing.');
  await expect(rehearse.result).toContainText(`You said: “${SAID_SECOND_MISS}”`);
  await expect(rehearse.result).toContainText('This one comes back once more at the end.');
  await rehearse.next.click();

  await expect(rehearse.position('Phrase 3 of 3 · Learn it')).toBeVisible();
  await rehearse.gotIt.click();
  await rehearse.fillIn(keepTrack?.gap_answer ?? '');
  await expect(rehearse.result).toContainText('Right.');
  await rehearse.next.click();
  await rehearse.sayIt();
  await expect(rehearse.result).toContainText('You used it.');
  await rehearse.next.click();

  await expect(rehearse.position('Once more at the end · 2 left')).toBeVisible();
  await expect(rehearse.step('Fill it in')).toContainText('Once more. Practice only.');
  await rehearse.fillIn(rollOut?.gap_answer ?? '');
  await expect(rehearse.result).toContainText('Right.');
  await expect(rehearse.result).not.toContainText('comes back');
  await rehearse.next.click();

  await expect(rehearse.position('Once more at the end · 1 left')).toBeVisible();
  await rehearse.sayIt();
  await expect(rehearse.result).toContainText('You used it.');
  await rehearse.finish.click();

  await expect(rehearse.summary).toContainText('3 new phrases to use.');
  await expect(rehearse.summary).toContainText('Try one of them in your next conversation.');
  await expect(rehearse.summary.getByRole('listitem')).toHaveCount(3);
  await expect(rehearse.summary.getByRole('listitem').nth(0)).toContainText('Second try');
  await expect(rehearse.summary.getByRole('listitem').nth(1)).toContainText('Second try');
  await expect(rehearse.summary.getByRole('listitem').nth(2)).toContainText('First try');
  await expect(rehearse.summary).toContainText(standOut?.meaning ?? '');
  expect(await tauri.calls('answer_phrase_drill')).toHaveLength(11);
  expect(await tauri.calls('answer_phrase_drill')).toContainEqual(
    expect.objectContaining({
      args: {
        sessionId: DRILL_SESSION_ID,
        item: 0,
        step: 'fill',
        tryNumber: 1,
        answer: 'rolled a fix',
      },
    }),
  );

  await rehearse.done.click();
  await expect(start.heading).toBeVisible();
});

test('Finish later leaves and reopening resumes at the same step', async ({
  app,
  start,
  rehearse,
  tauri,
}) => {
  tauri.phraseDrill.withDrill();
  await app.open();
  await start.openRehearse();

  await rehearse.gotIt.click();
  await expect(rehearse.position('Phrase 1 of 3 · Fill it in')).toBeVisible();
  await rehearse.finishLater.click();

  await expect(start.rehearse).toBeVisible();
  await start.openRehearse();
  await expect(rehearse.position('Phrase 1 of 3 · Fill it in')).toBeVisible();
  await expect(rehearse.missingWords).toBeVisible();
});

test('Learn it works without a translation when translation is unavailable', async ({
  app,
  start,
  rehearse,
  tauri,
}) => {
  tauri.phraseDrill.withDrill().untranslated();
  await app.open();
  await start.openRehearse();

  const learn = rehearse.step('Learn it');
  await expect(learn).toContainText('What it means');
  await expect.poll(() => tauri.calls('translate_phrase_drill_item')).toHaveLength(1);
  await expect(learn).not.toContainText('Перевод');
  await rehearse.gotIt.click();
  await expect(rehearse.position('Phrase 1 of 3 · Fill it in')).toBeVisible();
});

test('the drill waits while the phrases are prepared and shows them when they are ready', async ({
  app,
  start,
  rehearse,
  tauri,
}) => {
  tauri.phraseDrill.preparing();
  await app.open();
  await start.openRehearse();

  await expect(rehearse.eva).toContainText('I am preparing your phrases.');
  await expect(rehearse.position('Phrase 1 of 3 · Learn it')).toHaveCount(0);
  await tauri.phraseDrill.land();

  await expect(rehearse.position('Phrase 1 of 3 · Learn it')).toBeVisible();
  await expect(rehearse.gotIt).toBeVisible();
});

test('a failed preparation offers Try again', async ({ app, start, rehearse, tauri }) => {
  tauri.phraseDrill.failing();
  await app.open();
  await start.openRehearse();

  await expect(rehearse.eva).toContainText('I could not prepare the phrases this time.');
  await rehearse.tryAgain.click();

  await expect(rehearse.position('Phrase 1 of 3 · Learn it')).toBeVisible();
  expect(await tauri.calls('retry_phrase_drill')).toContainEqual(
    expect.objectContaining({ args: { sessionId: DRILL_SESSION_ID } }),
  );
});

test('Lock it in ends with Rehearse phrases, which opens the drill for that conversation', async ({
  app,
  start,
  talk,
  wrapup,
  lockIn,
  rehearse,
  tauri,
}) => {
  test.setTimeout(120_000);
  const { session, dialogue } = debriefConversation(undefined, [], [], FOCUS_RULE);
  tauri.coaching.available();
  tauri.speech.grantMicrophone();
  tauri.lockIn.offering();
  tauri.session.withOpenSession(session, dialogue);
  tauri.wrapup.finishingWith(wrapupSummary());
  tauri.phraseDrill.withDrill();
  await app.open();
  await start.continueSession();
  await talk.finish();
  await wrapup.take(forTwoYears.phrase).click();
  await wrapup.next();
  await wrapup.next();
  await wrapup.next();
  await expect(wrapup.summary).toBeVisible();
  await expect(wrapup.summary).toContainText('Rehearse 5 phrases');
  await wrapup.lockItIn.click();

  for (const _item of lockInItems) await lockIn.skipFix();
  for (const round of [1, 2, 3, 4]) {
    for (const item of lockInItems) {
      if (round === 1) await lockIn.choose(item.corrected);
      if (round === 2) await lockIn.fillGap(GAP_WORDS[item.mistake_id]);
      if (round === 3) await lockIn.write(item.corrected);
      if (round === 4) await lockIn.sayIt();
      await expect(lockIn.right).toBeVisible();
      await lockIn.next.click();
    }
  }
  await expect(lockIn.summary).toBeVisible();
  await lockIn.rehearseAnswers.click();

  await expect(rehearse.heading).toBeVisible();
  await expect(rehearse.position('Phrase 1 of 3 · Learn it')).toBeVisible();
  const sessionCalls = (await tauri.calls('start_phrase_drill')).filter(
    (call) => call.args.sessionId !== null,
  );
  expect(sessionCalls).toEqual([
    expect.objectContaining({ args: { sessionId: expect.any(Number) } }),
  ]);

  await rehearse.finishLater.click();
  await expect(wrapup.summary).toBeVisible();
  await expect(wrapup.summary).toContainText('Locked in. They come back tomorrow.');
  await expect(wrapup.rehearseAnswers).toBeVisible();
});

test('the Start screen hides Rehearse while there are no phrases', async ({ app, start }) => {
  await app.open();
  await expect(start.mockInterview).toBeVisible();
  await expect(start.rehearse).toHaveCount(0);
});
