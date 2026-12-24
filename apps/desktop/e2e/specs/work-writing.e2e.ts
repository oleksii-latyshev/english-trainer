import { SAID_ALL, workDraft, workParts, workSituation } from '../data/work-writing';
import { expect, test } from '../fixtures';

test('a Slack reply is written, checked and said aloud in three parts with one word missed', async ({
  app,
  start,
  writeForWork,
  tauri,
}) => {
  tauri.speech.grantMicrophone();
  tauri.workWriting.hearing(...SAID_ALL);
  await app.open();
  await expect(start.heading).toBeVisible();

  await writeForWork.openFromStart.click();
  await expect(writeForWork.heading).toBeVisible();
  await writeForWork.kind('Slack reply').click();
  await expect(writeForWork.page.getByText(workSituation.message)).toBeVisible();
  expect(await tauri.calls('get_work_situation')).toEqual([
    expect.objectContaining({ args: { kind: 'slack_reply', offset: 0 } }),
  ]);

  await writeForWork.message.fill(workDraft);
  await writeForWork.checkButton.click();
  await expect(writeForWork.feedback).toBeVisible();
  await expect(writeForWork.feedback).toContainText('Correctness');
  await expect(writeForWork.feedback.locator('s', { hasText: 'find' })).toBeVisible();
  await expect(writeForWork.feedback.locator('mark', { hasText: 'found' })).toBeVisible();
  await expect(writeForWork.feedback).toContainText(
    'It already happened, so the past tense: found.',
  );
  const [check] = await tauri.calls('check_work_message');
  expect(check.args.draft).toBe(workDraft);

  await writeForWork.sayIt.click();
  await expect(writeForWork.part('Part 1 of 3')).toContainText(workParts[0] ?? '');
  await writeForWork.speakPart();
  await expect(writeForWork.page.getByText('All there.')).toBeVisible();
  await writeForWork.nextPart.click();

  await expect(writeForWork.part('Part 2 of 3')).toBeVisible();
  await writeForWork.speakPart();
  await expect(writeForWork.page.getByText('Almost. “rather” is missing.')).toBeVisible();
  await expect(writeForWork.page.getByText('You said: “I would not ship it today”')).toBeVisible();
  await writeForWork.nextPart.click();

  await expect(writeForWork.part('Part 3 of 3')).toBeVisible();
  await writeForWork.speakPart();
  await expect(writeForWork.page.getByText('All there.')).toBeVisible();
  await writeForWork.finish.click();

  await expect(writeForWork.summary).toContainText('You wrote it and said it.');
  await expect(writeForWork.summary).toContainText('1 word missed');
  await expect(writeForWork.summary.getByText('All said')).toHaveCount(2);
  const spoken = await tauri.calls('check_work_spoken_part');
  expect(spoken.map((call) => call.args.part)).toEqual(workParts);
});

test('a failed check keeps the draft and offers Try again', async ({
  app,
  writeForWork,
  tauri,
}) => {
  tauri.workWriting.failingTheFirstCheck();
  await app.open();

  await writeForWork.openFromStart.click();
  await writeForWork.kind('Slack reply').click();
  await writeForWork.message.fill(workDraft);
  await writeForWork.checkButton.click();

  await expect(writeForWork.page.getByRole('alert')).toContainText('Your draft is kept');
  await expect(writeForWork.message).toHaveValue(workDraft);
  await writeForWork.tryAgain.click();
  await expect(writeForWork.feedback).toBeVisible();
});

test('a running check can be cancelled back to the kept draft', async ({
  app,
  writeForWork,
  tauri,
}) => {
  tauri.workWriting.available();
  await app.open();

  await writeForWork.openFromStart.click();
  await writeForWork.kind('Slack reply').click();
  await writeForWork.message.fill(workDraft);
  await writeForWork.checkButton.click();
  await writeForWork.cancelCheck.click();

  await expect(writeForWork.message).toHaveValue(workDraft);
  await expect(writeForWork.feedback).toBeHidden();
  await writeForWork.checkButton.click();
  await expect(writeForWork.feedback).toBeVisible();
});
