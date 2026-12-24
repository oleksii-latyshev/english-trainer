import { earlierPhrases, phrases } from '../data/daily-phrases';
import { expect, test } from '../fixtures';

test('due phrases of earlier days come back before the new ones, and a spoken answer reviews the card', async ({
  app,
  lesson,
  tauri,
}) => {
  tauri.dailyPhrases
    .withPhrases(phrases)
    .withEarlier(earlierPhrases)
    .hears('I have to sort out this bug before the release.');
  tauri.speech.grantMicrophone();
  await app.open();
  await lesson.startLesson.click();

  await expect(lesson.earlierHeading).toBeVisible();
  await expect(lesson.phrasesLine).toHaveText('Phrase 1 of 2 · Due for review');
  await expect(lesson.earlierCard).toContainText(earlierPhrases[0].prompt);
  await expect(lesson.earlierCard).not.toContainText(earlierPhrases[0].sentence);
  await lesson.recordUse.click();
  await expect(lesson.stopUse).toBeEnabled();
  await lesson.stopUse.click();
  await expect(lesson.heardUse).toHaveValue('I have to sort out this bug before the release.');
  await lesson.useCheck.click();
  await expect(lesson.earlierCard).toContainText('You remembered it.');
  await expect(lesson.earlierCard).toContainText('It moves up in Memory.');
  await expect(lesson.earlierCard).toContainText(earlierPhrases[0].sentence);
  await lesson.phraseNext.click();

  await expect(lesson.phrasesLine).toHaveText('Phrase 2 of 2 · Due for review');
  await expect(lesson.earlierCard).toContainText(earlierPhrases[1].prompt);
  await lesson.buildShowMe.click();
  await expect(lesson.earlierCard).toContainText('Here it is.');
  await expect(lesson.earlierCard).toContainText('It stays due and comes back tomorrow.');
  await lesson.phraseNext.click();

  await expect(lesson.phrasesHeading).toBeVisible();
  await expect(lesson.phrasesLine).toHaveText('Phrase 1 of 2 · Meet');
  const answered = (await tauri.calls('answer_earlier_phrase')).map((call) => call.args);
  expect(answered).toEqual([
    {
      position: 0,
      answer: 'I have to sort out this bug before the release.',
      input: 'spoken',
    },
    { position: 1, answer: null, input: 'typed' },
  ]);
});

test('a typed answer with the earlier phrase is right but leaves it due', async ({
  app,
  lesson,
  tauri,
}) => {
  tauri.dailyPhrases.withPhrases(phrases).withEarlier(earlierPhrases.slice(0, 1));
  await app.open();
  await lesson.startLesson.click();

  await lesson.answerTyped('We sorted out the bug.');
  await expect(lesson.earlierCard).toContainText('Right.');
  await expect(lesson.earlierCard).toContainText('Typed answers keep it due.');
  await lesson.phraseNext.click();
  await expect(lesson.phrasesLine).toHaveText('Phrase 1 of 2 · Meet');
});

test('with nothing due the phrases start at the new ones', async ({ app, lesson, tauri }) => {
  tauri.dailyPhrases.withPhrases(phrases);
  await app.open();
  await lesson.startLesson.click();

  await expect(lesson.phrasesLine).toHaveText('Phrase 1 of 2 · Meet');
  await expect(lesson.earlierHeading).toHaveCount(0);
  expect(await tauri.calls('answer_earlier_phrase')).toHaveLength(0);
});
