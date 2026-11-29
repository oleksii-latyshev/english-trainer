import { interviewQuestions } from '../data/interview';
import { writtenAnswer } from '../data/sessions';
import { expect, test } from '../fixtures';

const QUESTIONS = interviewQuestions.length;

test.beforeEach(({ tauri }) => {
  tauri.interview.available();
});

test('the start screen offers a mock interview of each kind', async ({ app, start }) => {
  await app.open();

  await expect(start.mockInterview).toBeVisible();
  for (const name of ['HR', 'Behavioural', 'Technical']) {
    await expect(start.mockInterview.getByRole('button', { name })).toBeEnabled();
  }
});

test('starting a mock interview opens a voice session at question one of six', async ({
  app,
  start,
  talk,
  tauri,
}) => {
  await app.open();
  await start.mockInterview.getByRole('button', { name: 'Behavioural' }).click();

  await expect(app.text(interviewQuestions[0])).toBeVisible();
  await expect(talk.questionProgress(1, QUESTIONS)).toBeVisible();
  const [call] = await tauri.calls('start_practice_session');
  expect(call.args.options).toMatchObject({
    topic_id: 'job_interview_behavioural',
    practice_mode: 'voice',
    mock_interview: true,
  });
});

test('each answer moves the counter and the last one ends in the wrap-up', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  await app.open();
  await start.mockInterview.getByRole('button', { name: 'Behavioural' }).click();

  await talk.composer.typeInstead();
  for (let answered = 0; answered < QUESTIONS; answered += 1) {
    await expect(talk.questionProgress(answered + 1, QUESTIONS)).toBeVisible();
    await expect(app.text(interviewQuestions[answered])).toBeVisible();
    await talk.composer.writeAndSend(writtenAnswer);
  }

  await expect(wrapup.heading).toBeVisible();
  expect(await tauri.session.finished()).toMatchObject({
    turn_count: QUESTIONS,
    target_turns: QUESTIONS,
  });
});
