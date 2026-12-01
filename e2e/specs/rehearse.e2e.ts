import { debriefConversation, forTwoYears } from '../data/debrief';
import { lockInItems } from '../data/lock-in';
import {
  REHEARSE_SESSION_ID,
  rehearseCards,
  SAID_FIRST,
  SAID_FIRST_MISS,
  SAID_SECOND,
  SAID_THIRD,
  SAID_THIRD_MISS,
} from '../data/rehearse';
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

const [first, , third] = rehearseCards;

test('from the Lock it in summary through three passes with a miss, Peek and the summary', async ({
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
  tauri.rehearse
    .withCards()
    .hearing(
      SAID_FIRST,
      SAID_FIRST_MISS,
      SAID_FIRST,
      SAID_FIRST,
      SAID_SECOND,
      SAID_SECOND,
      SAID_SECOND,
      SAID_THIRD,
      SAID_THIRD,
      SAID_THIRD_MISS,
    );
  await app.open();
  await start.continueSession();
  await talk.finish();
  await wrapup.take(forTwoYears.phrase).click();
  await wrapup.next();
  await wrapup.next();
  await wrapup.next();
  await expect(wrapup.summary).toBeVisible();
  await wrapup.lockItIn.click();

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
  await expect(rehearse.position('Answer 1 of 3 · Read it')).toBeVisible();
  await expect(rehearse.card('Read it')).toContainText('Read your better answer aloud.');
  await expect(rehearse.card('Read it')).toContainText(first.better);
  await expect(rehearse.hearAgain).toBeVisible();
  const sessionCalls = (await tauri.calls('start_rehearsal')).filter(
    (call) => call.args.sessionId !== null,
  );
  expect(sessionCalls).toEqual([
    expect.objectContaining({ args: { sessionId: expect.any(Number) } }),
  ]);

  await rehearse.sayIt();
  await expect(rehearse.note).toContainText('You said every marked word.');
  await rehearse.nextPass.click();

  await expect(rehearse.position('Answer 1 of 3 · With gaps')).toBeVisible();
  await expect(rehearse.card('With gaps')).toContainText(
    'Say it whole. Fill the blanks from memory.',
  );
  await expect(rehearse.card('With gaps')).not.toContainText('straight');
  await rehearse.sayIt();
  await expect(rehearse.note).toContainText('Almost. Some marked words are missing.');
  await expect(rehearse.card('With gaps')).toContainText(`You said: “${SAID_FIRST_MISS}”`);
  await rehearse.again.click();
  await expect(rehearse.position('Answer 1 of 3 · With gaps')).toBeVisible();
  await rehearse.sayIt();
  await expect(rehearse.note).toContainText('You said every marked word.');
  await rehearse.nextPass.click();

  await expect(rehearse.position('Answer 1 of 3 · From memory')).toBeVisible();
  await expect(rehearse.card('From memory')).not.toContainText('home');
  await rehearse.peek.click();
  await expect(rehearse.card('From memory')).toContainText(
    'Peeked · this pass counts as practice with help',
  );
  await rehearse.sayIt();
  await expect(rehearse.note).toContainText('You said every marked word.');
  await rehearse.nextAnswer.click();

  await expect(rehearse.position('Answer 2 of 3 · Read it')).toBeVisible();
  await rehearse.sayIt();
  await rehearse.nextPass.click();
  await rehearse.sayIt();
  await rehearse.nextPass.click();
  await rehearse.sayIt();
  await expect(rehearse.note).toContainText('You said every marked word.');
  await rehearse.nextAnswer.click();

  await expect(rehearse.position('Answer 3 of 3 · Read it')).toBeVisible();
  await rehearse.sayIt();
  await rehearse.nextPass.click();
  await rehearse.sayIt();
  await rehearse.nextPass.click();
  await rehearse.sayIt();
  await expect(rehearse.note).toContainText('Almost. Some marked words are missing.');
  await rehearse.finish.click();

  await expect(rehearse.summary).toContainText('You can say them now.');
  await expect(rehearse.summary).toContainText(first.question);
  await expect(rehearse.summary).toContainText('With Peek · practice only');
  await expect(rehearse.summary).toContainText('From memory · back in 3 days');
  await expect(rehearse.summary).toContainText('Not all yet · practice only');
  expect(await tauri.calls('answer_rehearsal')).toHaveLength(10);
  expect(await tauri.calls('answer_rehearsal')).toContainEqual(
    expect.objectContaining({
      args: {
        sessionId: REHEARSE_SESSION_ID,
        sequence: third.sequence,
        pass: 3,
        transcript: SAID_THIRD_MISS,
        peeked: false,
      },
    }),
  );

  await rehearse.done.click();
  await expect(wrapup.summary).toBeVisible();
  await expect(wrapup.summary).toContainText('Locked in. They come back tomorrow.');
  await expect(wrapup.rehearseAnswers).toBeVisible();
});

test('the Start screen opens Rehearse without a session', async ({
  app,
  start,
  rehearse,
  tauri,
}) => {
  tauri.speech.grantMicrophone();
  tauri.rehearse.withCards().hearing(SAID_FIRST);
  await app.open();
  await expect(start.rehearse).toBeVisible();
  await start.rehearse.getByRole('button', { name: 'Rehearse answers' }).click();

  await expect(rehearse.heading).toBeVisible();
  await expect(rehearse.position('Answer 1 of 3 · Read it')).toBeVisible();
  expect(await tauri.calls('start_rehearsal')).toContainEqual(
    expect.objectContaining({ args: { sessionId: null } }),
  );
  await rehearse.finishLater.click();
  await expect(start.rehearse).toBeVisible();
});

test('the Start screen hides Rehearse while nothing can be rehearsed', async ({ app, start }) => {
  await app.open();
  await expect(start.mockInterview).toBeVisible();
  await expect(start.rehearse).toHaveCount(0);
});
