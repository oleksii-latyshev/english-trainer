import { chooseItem, sayItItem } from '../data/mistake-run';
import { expect, test } from '../fixtures';

test('Choose offers what was said and the version to keep', async ({
  app,
  mistakes,
  mistakeRun,
  tauri,
}) => {
  tauri.mistakes.withGroups();
  tauri.mistakeRun.withExercises([chooseItem]);
  await app.open();
  await app.sidebar.openMistakes();
  await mistakes.practiseAll.click();
  await expect(mistakeRun.exercise('Choose')).toBeVisible();
  await expect(mistakeRun.option(chooseItem.said)).toBeVisible();
  await mistakeRun.option(chooseItem.corrected).click();

  await expect(mistakeRun.right).toBeVisible();
  expect(await tauri.calls('answer_mistake_step')).toEqual([
    expect.objectContaining({
      args: { runId: 7, position: 0, answer: chooseItem.corrected, input: 'typed' },
    }),
  ]);
});

test('every exercise shows what was said in the conversation', async ({ app, mistakes, tauri }) => {
  tauri.mistakes.withGroups();
  tauri.speech.grantMicrophone();
  tauri.mistakeRun.withExercises([sayItItem]);
  await app.open();
  await app.sidebar.openMistakes();
  await mistakes.practiseAll.click();
  await expect(app.text(`In the conversation you said: “${sayItItem.said}”`)).toBeVisible();
});
