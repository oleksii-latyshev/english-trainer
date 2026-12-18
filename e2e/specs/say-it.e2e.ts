import { sayItPrompts } from '../data/check-in';
import { expect, test } from '../fixtures';

test('a typed sentence is checked, shows the natural version and a miss says why', async ({
  panel,
  tauri,
}) => {
  tauri.checkIn.askingToSayIt(sayItPrompts);
  await panel.open();
  await panel.sayIt.click();
  await expect(panel.text('Я сегодня устал, однако продолжаю работать.')).toBeVisible();
  await expect(panel.text('however')).toBeVisible();

  await panel.typeInstead.click();
  await panel.typedAnswer.fill('I am tired but I keep working.');
  await panel.check.click();

  await expect(panel.text('Almost — one fix')).toBeVisible();
  await expect(panel.card('You said')).toContainText('I am tired but I keep working.');
  await expect(panel.card('More natural')).toContainText(
    'I am tired today; however, I keep working.',
  );
  await expect(panel.text('Use "however" in your sentence.')).toBeVisible();
  expect(await tauri.calls('answer_say_it_prompt')).toEqual([
    expect.objectContaining({
      args: { prompt_id: 1, answer: 'I am tired but I keep working.', input: 'typed' },
    }),
  ]);
  await expect.poll(async () => (await tauri.calls('finish_check_in')).length).toBe(1);

  await panel.sayItAgain.click();
  await expect(panel.text('Я сегодня устал, однако продолжаю работать.')).toBeVisible();
  await expect(panel.startSpeaking).toBeVisible();
  expect(await tauri.calls('next_say_it_prompt')).toHaveLength(1);
});

test('a spoken sentence with the phrase passes and counts as a review', async ({
  panel,
  tauri,
}) => {
  tauri.speech.grantMicrophone();
  tauri.checkIn.askingToSayIt(sayItPrompts).hearing('I am tired; however, I keep working.');
  await panel.open();
  await panel.sayIt.click();
  await expect(panel.text('Я сегодня устал, однако продолжаю работать.')).toBeVisible();

  await panel.answerAloud();

  await expect(panel.text('You used')).toBeVisible();
  await expect(panel.text('Counted as a review in Memory.')).toBeVisible();
  await expect(panel.sayItAgain).toHaveCount(0);
  expect(await tauri.calls('answer_say_it_prompt')).toEqual([
    expect.objectContaining({
      args: { prompt_id: 1, answer: 'I am tired; however, I keep working.', input: 'spoken' },
    }),
  ]);

  await panel.done.click();
  await expect(panel.phraseLabel).toBeVisible();
});

test('Say it in English tells you when there is nothing to practise', async ({ panel }) => {
  await panel.open();
  await panel.sayIt.click();

  await expect(panel.text('Nothing to practise yet.')).toBeVisible();
});
