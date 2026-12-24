import { SAID_BOTH, SAID_NOTHING_NEW, weekendCard, workCard } from '../data/say-better';
import { expect, test } from '../fixtures';

test('a run of two cards hides the better version until the learner has spoken', async ({
  app,
  mistakes,
  page,
  sayBetter,
  tauri,
}) => {
  tauri.mistakes.withGroups();
  tauri.speech.grantMicrophone();
  tauri.sayBetter.withCards([weekendCard, workCard]).hearing(SAID_BOTH, SAID_NOTHING_NEW);
  await app.open();
  await app.sidebar.openMistakes();
  await expect(sayBetter.action).toHaveText('Say it better (2)');
  await sayBetter.action.click();

  await expect(sayBetter.progress(1, 2)).toBeVisible();
  await expect(app.text(`Eva asked: ${weekendCard.question}`)).toBeVisible();
  await expect(app.text(`You said: ${weekendCard.said}`)).toBeVisible();
  await expect(sayBetter.versionToKeep).toHaveCount(0);
  await expect(app.text(weekendCard.target)).toHaveCount(0);

  await sayBetter.answerAloud();
  await expect(sayBetter.versionToKeep).toBeVisible();
  await expect(app.text('You said it. This one comes back in 3 days.')).toBeVisible();
  await expect(page.getByText('went to the mountains', { exact: true })).toBeVisible();
  await sayBetter.next.click();

  await expect(sayBetter.progress(2, 2)).toBeVisible();
  await expect(app.text(`Eva asked: ${workCard.question}`)).toBeVisible();
  await sayBetter.answerAloud();
  await expect(app.text('Not all of it yet. This one comes back tomorrow.')).toBeVisible();
  await expect(page.getByText('get ahead', { exact: true })).toBeVisible();
  await sayBetter.finish.click();

  await expect(sayBetter.summary).toContainText('You said 1 of 2 better.');
  expect(await tauri.calls('answer_say_better_card')).toEqual([
    expect.objectContaining({
      args: { sessionId: 11, sequence: 2, transcript: SAID_BOTH },
    }),
    expect.objectContaining({
      args: { sessionId: 12, sequence: 1, transcript: SAID_NOTHING_NEW },
    }),
  ]);

  await sayBetter.backToMistakes.click();
  await expect(mistakes.heading).toBeVisible();
  await expect(sayBetter.action).toBeDisabled();
});

test('Say it better is off while no earlier answer is due', async ({
  app,
  mistakes,
  sayBetter,
  tauri,
}) => {
  tauri.mistakes.withGroups();
  tauri.sayBetter.withCards([]);
  await app.open();
  await app.sidebar.openMistakes();
  await expect(mistakes.heading).toBeVisible();
  await expect(sayBetter.action).toBeDisabled();
});
