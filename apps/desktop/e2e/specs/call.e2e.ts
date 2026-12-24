import { openingQuestion } from '../data/sessions';
import { expect, test } from '../fixtures';

const MISTAKE = 'I have went there with my friends.';
const RECAST = 'Oh nice! I went there with my friends.';

test('the voice talk is a call that fills the window, with mute, captions and end', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  tauri.streaming.withWarmMicrophone();
  await app.open();
  await start.start();
  const { call } = talk;

  await expect(call.screen).toBeVisible();
  await expect(app.sidebar.talkButton).toHaveCount(0);
  await expect(call.captions.getByText(openingQuestion, { exact: true })).toBeVisible();

  await call.mute();
  await expect(call.mutedStatus).toBeVisible();
  await call.unmute();
  await expect(call.mutedStatus).toHaveCount(0);

  await call.toggleCaptions();
  await expect(call.captions.getByText(openingQuestion)).toHaveCount(0);
  await call.toggleCaptions();
  await expect(call.captions.getByText(openingQuestion, { exact: true })).toBeVisible();

  await call.end();
  await expect(wrapup.heading).toBeVisible();
  await wrapup.talkMore();
  await expect(app.sidebar.talkButton).toBeVisible();
});

test('End call works while the microphone is listening', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  tauri.streaming.withWarmMicrophone();
  tauri.rescue.available();
  await app.open();
  await start.start();
  await talk.recorder.startAndWaitForSignal();

  await talk.call.end();

  await expect(wrapup.heading).toBeVisible();
  expect(await tauri.calls('send_practice_turn')).toHaveLength(0);
});

test('Mute drops the open recording and keeps the question', async ({
  app,
  start,
  talk,
  tauri,
}) => {
  tauri.streaming.withWarmMicrophone();
  tauri.rescue.available();
  await app.open();
  await start.start();
  await talk.recorder.startAndWaitForSignal();

  await talk.call.mute();

  await expect(talk.call.mutedStatus).toBeVisible();
  await expect(talk.call.captions.getByText(openingQuestion, { exact: true })).toBeVisible();
  expect(await tauri.calls('send_practice_turn')).toHaveLength(0);
});

test('a correction inside Eva’s reply marks the fixed words', async ({
  app,
  start,
  talk,
  tauri,
}) => {
  tauri.correction.onNextAnswer({
    reply: RECAST,
    question: 'Say it once more?',
    words: 'I went',
  });
  await app.open();
  await start.start();

  await talk.composer.typeInsteadAndSend(MISTAKE);

  await expect(talk.call.captions.getByRole('strong')).toHaveText('I went');
  await expect(talk.call.captions.getByText('Say it once more?')).toBeVisible();

  await talk.composer.writeAndSend('I went there with my friends.');
  await expect(talk.call.captions.getByRole('strong')).toHaveCount(0);
});

test('Type a word holds the call, says the English and keeps the question open', async ({
  app,
  start,
  talk,
  tauri,
}) => {
  tauri.rescue.available();
  await app.open();
  await start.start();
  const { call } = talk;

  const spokenBefore = (await tauri.speech.counts()).speechRequests;

  await call.openWordField();
  await expect(call.waitingStatus).toBeVisible();
  await expect(call.wordField).toBeFocused();
  await call.askForWord('кэш');

  await expect(call.captions.getByText('«кэш» — cache. Try it in a sentence.')).toBeVisible();
  await expect(call.wordField).toHaveCount(0);
  await expect(call.waitingStatus).toHaveCount(0);
  await expect(call.captions.getByText(openingQuestion, { exact: true })).toBeVisible();
  await expect
    .poll(async () => (await tauri.speech.counts()).speechRequests)
    .toBeGreaterThan(spokenBefore);
  expect(await tauri.calls('send_practice_turn')).toHaveLength(0);
});

test('a word Eva cannot find can be retried, and Escape closes the field', async ({
  app,
  start,
  talk,
  tauri,
}) => {
  tauri.rescue.failingFirstRequest();
  await app.open();
  await start.start();
  const { call } = talk;

  await call.openWordField();
  await call.askForWord('кэш');
  await expect(app.alert).toContainText('Eva could not find that word. Try again.');
  await call.retry();
  await expect(call.captions.getByText('«кэш» — cache. Try it in a sentence.')).toBeVisible();

  await call.openWordField();
  await app.pressEscape();
  await expect(call.wordField).toHaveCount(0);
});
