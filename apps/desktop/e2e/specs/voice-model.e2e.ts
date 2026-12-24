import { expect, test } from '../fixtures';

test('setup offers the natural voice download next to the speech model and downloads it with progress', async ({
  app,
  firstRun,
  tauri,
}) => {
  tauri.voiceModel.notDownloaded();
  tauri.naturalVoice.available();
  await app.open();
  await app.sidebar.openSettings();
  await firstRun.openFromSettings();

  const voice = firstRun.voiceDownload;
  await expect(voice.title).toHaveText("Download Eva's natural voice (~123 MB)");
  expect(await tauri.calls('download_voice_model')).toHaveLength(0);

  await voice.download.click();
  await expect(voice.progress).toBeVisible();
  await expect(app.text('61 MB of 123 MB')).toBeVisible();
  await voice.finish();

  await expect(voice.ready).toBeVisible();
  await expect(voice.download).toHaveCount(0);
  expect(await tauri.calls('download_voice_model')).toHaveLength(1);
  await expect.poll(async () => (await tauri.naturalVoice.state()).prewarms).toBe(1);
});

test('settings say the natural voice is not downloaded, keep system voices and switch to the list once it is', async ({
  app,
  settings,
  tauri,
}) => {
  tauri.voiceModel.notDownloaded();
  tauri.naturalVoice.available();
  await app.open();
  await app.sidebar.openSettings();

  await expect(settings.notDownloadedNotice).toBeVisible();
  await expect(settings.unavailableNotice).toHaveCount(0);
  await expect(settings.voices).toHaveCount(0);
  await expect(settings.voiceDownload.title).toBeVisible();

  await settings.voiceDownload.download.click();
  await expect(settings.voiceDownload.progress).toBeVisible();
  await settings.voiceDownload.finish();

  await expect(settings.voices.getByRole('radio')).toHaveCount(10);
  await expect(settings.notDownloadedNotice).toHaveCount(0);
  await expect(settings.voiceDownload.ready).toBeVisible();
});

test('cancelling the voice download goes back to the Download button', async ({
  app,
  settings,
  tauri,
}) => {
  tauri.voiceModel.notDownloaded();
  await app.open();
  await app.sidebar.openSettings();

  await settings.voiceDownload.download.click();
  await expect(settings.voiceDownload.progress).toBeVisible();
  await settings.voiceDownload.cancel.click();

  await expect(settings.voiceDownload.progress).toHaveCount(0);
  await expect(settings.voiceDownload.download).toBeVisible();
  expect(await tauri.calls('cancel_voice_model_download')).toHaveLength(1);
});

test('a failed voice download says why and a retry installs it', async ({
  app,
  settings,
  tauri,
}) => {
  tauri.voiceModel.notDownloaded().failingNextDownload();
  tauri.naturalVoice.available();
  await app.open();
  await app.sidebar.openSettings();

  await settings.voiceDownload.download.click();
  await expect(settings.voiceDownload.failure).toContainText('did not match its checksum');
  await expect(settings.voiceDownload.download).toHaveText('Try again');

  await settings.voiceDownload.download.click();
  await settings.voiceDownload.finish();
  await expect(settings.voiceDownload.ready).toBeVisible();
  await expect(settings.voiceDownload.failure).toHaveCount(0);
});

test('a downloaded voice that cannot start is reported as unavailable, not as a missing download', async ({
  app,
  settings,
  tauri,
}) => {
  tauri.naturalVoice.notReady();
  await app.open();
  await app.sidebar.openSettings();

  await expect(settings.unavailableNotice).toBeVisible();
  await expect(settings.notDownloadedNotice).toHaveCount(0);
  await expect(settings.voiceDownload.title).toHaveCount(0);
});
