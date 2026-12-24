import { expect, test } from '../fixtures';

const LONG_VOICE = 'Microsoft David - English (United States)';

test('on Windows setup offers no Apple provider and gives the API key room', async ({
  app,
  firstRun,
  tauri,
}) => {
  tauri.platform.windows();
  tauri.speech.grantMicrophone();
  await app.open();
  await app.sidebar.openSettings();
  await firstRun.openFromSettings();
  await firstRun.allowMicrophone.click();
  await firstRun.continueButton.click();

  await expect(app.heading('Who will Eva be?')).toBeVisible();
  await expect(firstRun.provider('Gemini')).toBeChecked();
  await expect(firstRun.providers.getByRole('radio')).toHaveCount(1);
  await expect(firstRun.provider('Apple on-device')).toHaveCount(0);
  await expect(app.text(/Stored encrypted on this computer/)).toBeVisible();
  const key = await firstRun.keyField.boundingBox();
  expect(key?.width).toBeGreaterThan(160);
});

test('on Windows the voice row keeps its text readable beside a long voice name', async ({
  app,
  firstRun,
  page,
  tauri,
}) => {
  tauri.platform.windows();
  tauri.speech.grantMicrophone();
  tauri.speech.withVoiceName(LONG_VOICE);
  tauri.naturalVoice.notReady();
  await app.open();
  await app.sidebar.openSettings();
  await firstRun.openFromSettings();
  await firstRun.allowMicrophone.click();
  await firstRun.continueButton.click();
  await firstRun.continueButton.click();

  const voice = page.getByRole('combobox', { name: "Eva's voice" });
  await expect(voice).toBeVisible();
  await expect(app.text(/Voices come from Windows/)).toBeVisible();
  await expect(page.getByText('macOS')).toHaveCount(0);
  const title = await page
    .locator('[data-slot="form-row"]')
    .filter({ has: voice })
    .getByText("Eva's voice", { exact: true })
    .boundingBox();
  expect(title?.width).toBeGreaterThan(80);
  const box = await voice.boundingBox();
  expect(box?.width).toBeLessThanOrEqual(220);
});

test('on Windows Settings offers no Apple provider', async ({ app, settings, page, tauri }) => {
  tauri.platform.windows();
  await app.open();
  await app.sidebar.openSettings();

  await expect(
    page.getByRole('radiogroup', { name: 'Conversation AI provider' }).getByRole('radio'),
  ).toHaveCount(2);
  await expect(page.getByRole('radio', { name: /^Apple on-device/ })).toHaveCount(0);
  await expect(settings.microphone).toBeVisible();
});
