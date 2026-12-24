import { initialSession } from '../data/sessions';
import { expect, test } from '../fixtures';
import type { FakeBackend } from '../fixtures/tauri';
import type { App } from '../pages/app';
import type { SettingsPage } from '../pages/settings-page';
import type { TalkPage } from '../pages/talk-page';

type Scene = {
  app: App;
  talk: TalkPage;
  settings: SettingsPage;
  tauri: FakeBackend;
};

async function answerAndFinishReply({ app, talk, settings, tauri }: Scene, planningPause: boolean) {
  tauri.streaming.holdingVoice().holdingProvider().withWarmMicrophone();
  tauri.session.withOpenSession(initialSession);
  await app.open();
  await app.sidebar.openSettings();
  await settings.listenAutomatically.check();
  if (planningPause) await settings.planningPause.check();
  await app.sidebar.openTalk();
  await talk.composer.typeInsteadAndSend('A useful tool helps me plan.');
  await expect.poll(() => tauri.streaming.spoken()).toHaveLength(1);
  await tauri.streaming.finishSpeech();
  await tauri.streaming.finishProvider();
  await expect.poll(() => tauri.streaming.spoken()).toHaveLength(2);
  await tauri.streaming.finishSpeech();
}

test('with the planning pause on, Talk shows the answer frame after Eva speaks and Speak now opens the microphone', async ({
  app,
  talk,
  settings,
  tauri,
  page,
}) => {
  await answerAndFinishReply({ app, talk, settings, tauri }, true);

  const pause = page.getByRole('region', { name: 'Plan your answer' });
  await expect(pause).toBeVisible();
  await expect(pause).toContainText(/^Plan your answer\d+s/u);
  await expect(pause).toContainText('Point — your answer in one sentence');
  await expect(pause).toContainText('Reason — why: because…');
  await expect(pause).toContainText('Example — once, when…');
  await expect(pause).toContainText('Wrap-up — so, overall…');
  await expect(talk.listening).toHaveCount(0);

  await pause.getByRole('button', { name: 'Speak now' }).click();

  await expect(pause).toHaveCount(0);
  await expect(talk.listening).toBeVisible();
});

test('with the planning pause off, the microphone opens right after Eva speaks', async ({
  app,
  talk,
  settings,
  tauri,
  page,
}) => {
  await answerAndFinishReply({ app, talk, settings, tauri }, false);

  await expect(talk.listening).toBeVisible();
  await expect(page.getByRole('region', { name: 'Plan your answer' })).toHaveCount(0);
});
