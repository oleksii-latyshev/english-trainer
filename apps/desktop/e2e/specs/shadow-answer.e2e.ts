import { debriefConversation } from '../data/debrief';
import { wrapupSummary } from '../data/wrapup';
import { expect, test } from '../fixtures';

test('Shadow it plays the better version chunk by chunk, checks each one and sums up', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  const { session, dialogue } = debriefConversation();
  tauri.coaching.available().speaking('I shortlisted a few tools', 'and chose it in spring');
  tauri.speech.grantMicrophone();
  tauri.session.withOpenSession(session, dialogue);
  tauri.wrapup.finishingWith(wrapupSummary());
  await app.open();
  await start.continueSession();
  await talk.finish();
  await wrapup.next();
  await wrapup.next();
  await expect(wrapup.progress).toHaveText('3 / 3');

  const { speechRequests } = await tauri.speech.counts();
  await wrapup.shadowIt(3);
  const shadow = wrapup.shadow(3);
  await expect(shadow).toContainText('Chunk 1 of 2');
  await expect(shadow).toContainText('I shortlisted a few tools');
  await expect
    .poll(async () => (await tauri.speech.counts()).speechRequests)
    .toBe(speechRequests + 1);

  await wrapup.sayChunk(3);
  await expect(shadow).toContainText('5 of 5 words');
  await shadow.getByRole('button', { name: 'Next chunk' }).click();
  await expect(shadow).toContainText('Chunk 2 of 2');
  await expect(shadow).toContainText('and chose it last spring.');
  await expect
    .poll(async () => (await tauri.speech.counts()).speechRequests)
    .toBe(speechRequests + 2);

  await wrapup.sayChunk(3);
  await expect(shadow).toContainText('4 of 5 words');
  await expect(shadow.locator('[data-heard="false"]')).toHaveText('last ');
  await shadow.getByRole('button', { name: 'Finish' }).click();

  await expect(shadow).toContainText('You shadowed all 2 chunks · 9 of 10 words heard.');
  expect(await tauri.calls('check_shadow_chunk')).toEqual([
    expect.objectContaining({
      args: { chunk: 'I shortlisted a few tools', transcript: 'I shortlisted a few tools' },
    }),
    expect.objectContaining({
      args: { chunk: 'and chose it last spring.', transcript: 'and chose it in spring' },
    }),
  ]);
  await shadow.getByRole('button', { name: 'Close' }).click();
  await expect(shadow).toHaveCount(0);
  await expect(wrapup.review(3).getByRole('button', { name: 'Shadow it' })).toBeVisible();
});
