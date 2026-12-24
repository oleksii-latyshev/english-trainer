import { accessNeeded, nothingSelected, selectedPhrase } from '../data/word-capture';
import { expect, test } from '../fixtures';

test('the panel explains the selected words and saves them to Memory', async ({
  wordPanel,
  tauri,
}) => {
  tauri.wordCapture.selecting(selectedPhrase);
  await wordPanel.open();

  await expect(wordPanel.heading('ballpark figure')).toBeVisible();
  await expect(wordPanel.text('A simple English explanation of ballpark figure.')).toBeVisible();
  await expect(wordPanel.text('Перевод: ballpark figure')).toBeVisible();
  await expect(wordPanel.text('“Here is ballpark figure in a new sentence.”')).toBeVisible();
  expect(await tauri.calls('translate_text')).toEqual([
    expect.objectContaining({
      args: { request: { text: 'ballpark figure', context: selectedPhrase.context } },
    }),
  ]);

  await wordPanel.save.click();

  await expect(wordPanel.text('Saved to Memory. First review tomorrow.')).toBeVisible();
  expect(await tauri.calls('save_captured_word')).toEqual([
    expect.objectContaining({
      args: {
        phrase: 'ballpark figure',
        meaning: 'A simple English explanation of ballpark figure.',
      },
    }),
  ]);
  await wordPanel.openMemory.click();
  await expect
    .poll(async () => (await tauri.calls('open_in_main_window')).pop()?.args)
    .toEqual({ path: '/memory' });
});

test('a word already in Memory says so', async ({ wordPanel, tauri }) => {
  tauri.wordCapture.selecting(selectedPhrase).alreadySaved('ballpark figure');
  await wordPanel.open();

  await wordPanel.save.click();

  await expect(wordPanel.text('Already in Memory.')).toBeVisible();
});

test('a failed save shows why and keeps Save', async ({ wordPanel, tauri }) => {
  tauri.wordCapture.selecting(selectedPhrase).failingNextSave();
  await wordPanel.open();

  await wordPanel.save.click();

  await expect(wordPanel.text('Could not save the phrase. Please retry.')).toBeVisible();
  await wordPanel.save.click();
  await expect(wordPanel.text('Saved to Memory. First review tomorrow.')).toBeVisible();
});

test('with nothing selected the learner types the word', async ({ wordPanel, tauri }) => {
  tauri.wordCapture.selecting(nothingSelected);
  await wordPanel.open();
  await expect(wordPanel.heading('Select a word or a short phrase first')).toBeVisible();

  await wordPanel.lookUp('circle back');

  await expect(wordPanel.heading('circle back')).toBeVisible();
  await expect(wordPanel.text('Перевод: circle back')).toBeVisible();
  expect((await tauri.calls('translate_text')).pop()?.args).toEqual({
    request: { text: 'circle back', context: '' },
  });
});

test('a new capture replaces the open word', async ({ wordPanel, tauri }) => {
  tauri.wordCapture.selecting(selectedPhrase);
  await wordPanel.open();
  await expect(wordPanel.heading('ballpark figure')).toBeVisible();

  await tauri.wordCapture.capture({ ...selectedPhrase, id: 9, text: 'circle back', context: '' });

  await expect(wordPanel.heading('circle back')).toBeVisible();
  await expect(wordPanel.text('Перевод: circle back')).toBeVisible();
});

test('without Accessibility access it explains why and reads nothing', async ({
  wordPanel,
  tauri,
}) => {
  tauri.wordCapture.selecting(accessNeeded);
  await wordPanel.open();

  await expect(wordPanel.heading('Allow access to save words')).toBeVisible();
  await wordPanel.allowAccess.click();

  await expect.poll(async () => (await tauri.calls('request_word_capture_access')).length).toBe(1);
  expect(await tauri.calls('translate_text')).toHaveLength(0);
});

test('Escape closes the panel', async ({ wordPanel, tauri }) => {
  tauri.wordCapture.selecting(selectedPhrase);
  await wordPanel.open();
  await expect(wordPanel.heading('ballpark figure')).toBeVisible();

  await wordPanel.pressEscape();

  await expect.poll(async () => (await tauri.calls('hide_word_capture_panel')).length).toBe(1);
});

test('Settings turns word capture on and records a new shortcut', async ({
  app,
  settings,
  tauri,
}) => {
  await app.open();
  await app.sidebar.openSettings();
  await expect(settings.saveWords).not.toBeChecked();
  await expect(settings.currentShortcut).toHaveText('⌃⌥E');

  await settings.saveWords.click();
  await expect
    .poll(async () => (await tauri.calls('save_word_capture_settings')).pop()?.args)
    .toEqual({ settings: { enabled: true, shortcut: 'Control+Alt+E' } });

  await settings.recordShortcut('Control+Alt+KeyD');

  await expect
    .poll(async () => (await tauri.calls('save_word_capture_settings')).pop()?.args)
    .toEqual({ settings: { enabled: true, shortcut: 'Control+Alt+D' } });
  await expect(settings.currentShortcut).toHaveText('⌃⌥D');
});
