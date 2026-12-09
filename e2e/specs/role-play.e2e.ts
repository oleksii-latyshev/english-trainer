import { estimateBrief, estimateLines, missedPhrase } from '../data/role-play';
import { writtenAnswer } from '../data/sessions';
import { expect, test } from '../fixtures';

const STEPS = estimateLines.length;

test.beforeEach(({ tauri }) => {
  tauri.rolePlay.available();
});

test('the start screen offers the five work role-plays', async ({ app, start }) => {
  await app.open();

  await expect(start.rolePlays).toBeVisible();
  for (const name of ['Standup', 'Architecture', 'Estimate', 'Incident', 'Small talk']) {
    await expect(start.rolePlays.getByRole('button', { name })).toBeEnabled();
  }
});

test('Estimate starts a voice session with the situation and goal', async ({
  app,
  start,
  talk,
  tauri,
}) => {
  await app.open();
  await start.startRolePlay('Estimate');

  await expect(app.text(estimateBrief.situation)).toBeVisible();
  await expect(app.text(estimateBrief.goal)).toBeVisible();
  await expect(app.text('Eva plays a product manager')).toBeVisible();
  await expect(talk.stepProgress(1, STEPS)).toBeVisible();
  const [call] = await tauri.calls('start_practice_session');
  expect(call.args.options).toMatchObject({
    topic_id: 'role_play_estimate',
    practice_mode: 'voice',
    mock_interview: true,
  });
});

test('four answers move the step and end in the wrap-up with the goal check', async ({
  app,
  start,
  talk,
  wrapup,
}) => {
  await app.open();
  await start.startRolePlay('Estimate');

  await talk.composer.typeInstead();
  for (let answered = 0; answered < STEPS; answered += 1) {
    await expect(talk.stepProgress(answered + 1, STEPS)).toBeVisible();
    await talk.composer.writeAndSend(writtenAnswer);
  }

  await expect(wrapup.heading).toBeVisible();
  await expect(wrapup.goalCheck.getByText('Not reached yet')).toBeVisible();
  await expect(wrapup.goalCheck.getByText('Agree on a date')).toBeVisible();
  await expect(wrapup.goalCheck.getByText('Phrases that would have helped')).toBeVisible();
  await expect(wrapup.goalCheck.getByText(`“${missedPhrase}”`)).toBeVisible();
});
