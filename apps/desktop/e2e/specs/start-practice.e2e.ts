import { daysAgo, spokenToday } from '../data/activity';
import { debriefConversation } from '../data/debrief';
import { travelConversation, workConversation } from '../data/history';
import { interviewQuestions } from '../data/interview';
import { retellTranscripts } from '../data/retell';
import { wrapupSummary } from '../data/wrapup';
import { expect, test } from '../fixtures';

test('a due phrase offers a quiet warm-up line that starts the warm-up first', async ({
  app,
  start,
  tauri,
}) => {
  tauri.review.withDuePhrase();
  await app.open();

  await expect(start.warmupSwitch).toBeVisible();
  await expect(app.text('Warm up with 1 due phrase first')).toBeVisible();
  await start.chooseWarmupFirst();
  await start.start();

  await expect(start.skipWarmupButton).toBeVisible();
});

test('without a due phrase there is no warm-up line', async ({ app, start }) => {
  await app.open();

  await expect(start.heading).toBeVisible();
  await expect(start.warmupSwitch).toHaveCount(0);
});

test('the Other practice tiles open Retell and Rehearse and start a mock interview', async ({
  app,
  retell,
  start,
  tauri,
}) => {
  tauri.interview.available();
  tauri.phraseDrill.withDrill();
  tauri.retell.withTranscripts(retellTranscripts);
  await app.open();

  await expect(start.otherPractice).toContainText('Other practice · not a conversation');
  await expect(start.retell).toContainText('Open');
  await expect(start.rehearse).toBeVisible();
  await expect(start.mockInterview).toBeVisible();

  await start.openRetell();
  await expect(retell.heading).toBeVisible();
  await app.sidebar.openTalk();
  await start.startInterview('HR');
  await expect(app.text(interviewQuestions[0])).toBeVisible();
  const [call] = await tauri.calls('start_practice_session');
  expect(call.args.options).toMatchObject({ topic_id: 'job_interview_hr', mock_interview: true });
});

test('without anything to rehearse the Rehearse tile is not shown', async ({ app, start }) => {
  await app.open();

  await expect(start.retell).toBeVisible();
  await expect(start.mockInterview).toBeVisible();
  await expect(start.rehearse).toHaveCount(0);
});

test('the pill names the mistakes of the last conversation that are not locked in and opens Lock it in', async ({
  app,
  lockIn,
  start,
  tauri,
}) => {
  const { dialogue } = debriefConversation();
  tauri.history.with([workConversation], { ...wrapupSummary(), turn_count: 3 }, dialogue);
  tauri.lockIn.offering();
  await app.open();

  await expect(start.lockInPill).toHaveText(
    /^3 mistakes from (today|yesterday) are not locked in yet · \d+ min$/,
  );
  await start.lockInPill.click();

  await expect(lockIn.heading).toBeVisible();
});

test('without anything to lock in there is no pill', async ({ app, start, tauri }) => {
  const { dialogue } = debriefConversation();
  tauri.history.with([workConversation], { ...wrapupSummary(), turn_count: 3 }, dialogue);
  await app.open();

  await expect(start.lastConversation).toBeVisible();
  await expect(start.lockInPill).toHaveCount(0);
});

test('the last conversation line opens its Debrief and See all lists the conversations', async ({
  app,
  conversations,
  start,
  wrapup,
  tauri,
}) => {
  const { dialogue } = debriefConversation();
  tauri.history.with(
    [workConversation, travelConversation],
    { ...wrapupSummary(), turn_count: 3 },
    dialogue,
  );
  await app.open();

  await expect(start.lastConversation).toContainText('Work & technology');
  await start.openLastDebrief();
  await expect(wrapup.reopenedHeading).toBeVisible();
  await wrapup.leaveButton.click();
  await start.seeAllConversations();
  await expect(conversations.heading).toBeVisible();
});

test('the speaking activity grid is on Progress, read from local data', async ({
  app,
  progress,
  start,
  tauri,
}) => {
  tauri.activity.with([spokenToday, daysAgo(40, 9)]);
  await app.open();

  await expect(start.heading).toBeVisible();
  await expect(progress.activity).toHaveCount(0);
  await app.sidebar.openProgress();

  await expect(progress.activity).toContainText(/21 min in the last \d+ weeks · 2 days you spoke/);
  await expect(progress.activity.getByTitle(/ · 12 min$/)).toHaveCount(1);
  await expect(progress.activity.getByTitle(/ · 9 min$/)).toHaveCount(1);
  await expect(progress.thisWeek).toBeVisible();
});

test('before the first conversation the activity on Progress stays calm instead of showing zeros', async ({
  app,
  progress,
}) => {
  await app.open();
  await app.sidebar.openProgress();

  await expect(progress.activity).toContainText(
    'Your speaking days will appear here after your first conversation.',
  );
  await expect(progress.activity).not.toContainText('0 min');
});
