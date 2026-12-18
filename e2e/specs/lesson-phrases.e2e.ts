import { phrases } from '../data/daily-phrases';
import { expect, test } from '../fixtures';
import { prepareConversation } from './lesson-flow';

test('Phrases of the day meets, builds, fills and uses each phrase, then hands over to Talk', async ({
  app,
  lesson,
  tauri,
}) => {
  tauri.dailyPhrases.withPhrases(phrases);
  await app.open();
  await lesson.startLesson.click();

  await expect(lesson.step('Phrases')).toHaveAttribute('aria-current', 'step');
  await expect(lesson.phrasesHeading).toBeVisible();
  await expect(lesson.phrasesLine).toHaveText('Phrase 1 of 2 · Meet');
  const meet = lesson.phraseStage('Meet');
  await expect(meet).toContainText('A word you were missing');
  await expect(meet).toContainText(phrases[0].source_note ?? '');
  await expect(meet).toContainText(phrases[0].pattern);
  await expect(meet).toContainText('What it means');
  await expect(meet).toContainText('Use it when');
  await expect(meet).toContainText('Not when');
  await expect(meet).toContainText('Your sentence, better');
  await expect(meet).toContainText(phrases[0].said);
  await expect(meet).toContainText('Often goes with');
  await expect(meet).toContainText('At work');
  await expect(meet).toContainText('Saved to Memory. It comes back in your reviews.');
  await lesson.nextPhrase.click();

  await expect(lesson.phrasesLine).toHaveText('Phrase 2 of 2 · Meet');
  await expect(meet).toContainText('Instead of “also”');
  await expect(meet).not.toContainText('Often goes with');
  await lesson.startPractising.click();

  await expect(lesson.phrasesLine).toHaveText('Phrase 1 of 2 · Build');
  const build = lesson.phraseStage('Build');
  await expect(build).toContainText(`Say it in English with ${phrases[0].phrase}`);
  await expect(build).toContainText(phrases[0].build?.prompt ?? '');
  await lesson.buildSentence('I moved the ticket to Done on our Kanban desk');
  await expect(build).toContainText('Close — here is one way to say it');
  await expect(build).toContainText('“desk” does not belong in this sentence.');
  await expect(build).toContainText(phrases[0].build_sentence);
  await expect(build).toContainText(`Also accepted: “${phrases[0].build?.accepted[1]}”`);
  await expect(build.getByRole('button', { name: 'Hear it' })).toBeVisible();
  await lesson.phraseNext.click();

  await expect(lesson.phrasesLine).toHaveText('Phrase 2 of 2 · Build');
  await expect(build).toContainText('Tap the words in order. Meaning:');
  await lesson.buildShowMe.click();
  await expect(build).toContainText('Here is one way to say it');
  await lesson.phraseNext.click();

  await expect(lesson.phrasesLine).toHaveText('Phrase 1 of 2 · Fill');
  const fill = lesson.phraseStage('Fill');
  await expect(fill).toContainText('Starts with: K… b…');
  await lesson.fillGap('Kanban');
  await expect(fill).toContainText(
    'Not quite. You wrote “Kanban”; the sentence needs “Kanban board”.',
  );
  await lesson.phraseNext.click();
  await lesson.fillGap(phrases[1].gap.answer);
  await expect(fill).toContainText('Right.');
  await lesson.phraseNext.click();

  await expect(lesson.phrasesLine).toHaveText('Phrase 1 of 2 · Use');
  const use = lesson.phraseStage('Use');
  await expect(use).toContainText(`Answer Eva in a sentence or two. Use ${phrases[0].phrase}.`);
  await lesson.answerTyped('We have a Kanban board in Jira.');
  await expect(use).toContainText('You said: “We have a Kanban board in Jira.”');
  await expect(use).toContainText('You used it.');
  await expect(use).toContainText('Eva checks the rest of the sentence in the Debrief.');
  await expect(lesson.tryAgain).toHaveCount(0);
  await lesson.phraseNext.click();

  await lesson.answerTyped('The release was late, also the demo broke.');
  await expect(use).toContainText('I did not hear “on top of that”.');
  await lesson.tryAgain.click();
  await lesson.answerTyped('We are late, also tired.');
  await expect(use).toContainText('I did not hear “on top of that”.');
  await expect(lesson.tryAgain).toHaveCount(0);
  await lesson.phraseNext.click();

  await expect(lesson.phrasesSummary).toContainText('2 phrases for today’s talk.');
  await expect(lesson.phrasesSummary).toContainText('A word you were missing');
  await expect(lesson.phrasesSummary).toContainText('Ready to use');
  await expect(lesson.phrasesSummary).toContainText('Needs practice');
  await expect(lesson.phrasesSummary).toContainText('All of them are in Memory. Review: tomorrow.');
  await lesson.phrasesNext.click();

  await expect(lesson.step('Talk')).toHaveAttribute('aria-current', 'step');
  const answered = (await tauri.calls('answer_daily_phrase')).map((call) => call.args);
  expect(answered.filter((args) => args.stage === 'meet')).toHaveLength(2);
  expect(
    answered.filter((args) => args.stage === 'build').map((args) => args.answer === null),
  ).toEqual([false, true]);
  expect(answered.filter((args) => args.stage === 'use' && args.answer !== null)).toHaveLength(3);
});

test('the microphone is ready on the next phrase after a failed recording was left for typing', async ({
  app,
  lesson,
  tauri,
}) => {
  tauri.dailyPhrases.withPhrases(phrases);
  await app.open();
  await lesson.startLesson.click();
  await lesson.nextPhrase.click();
  await lesson.startPractising.click();
  await lesson.buildShowMe.click();
  await lesson.phraseNext.click();
  await lesson.buildShowMe.click();
  await lesson.phraseNext.click();
  await lesson.fillGap(phrases[0].gap.answer);
  await lesson.phraseNext.click();
  await lesson.fillGap(phrases[1].gap.answer);
  await lesson.phraseNext.click();

  await expect(lesson.phrasesLine).toHaveText('Phrase 1 of 2 · Use');
  await lesson.recordUse.click();
  await expect(lesson.phraseStage('Use').getByRole('alert')).toContainText('Microphone access');
  await lesson.answerTyped('We have a Kanban board in Jira.');
  await lesson.phraseNext.click();

  await expect(lesson.phrasesLine).toHaveText('Phrase 2 of 2 · Use');
  await expect(lesson.recordUse).toBeEnabled();
  await expect(lesson.phraseStage('Use')).toContainText('Press and answer aloud');
});

test('Phrases of the day resumes at the step the app points to after Finish later', async ({
  app,
  lesson,
  tauri,
}) => {
  tauri.dailyPhrases.withPhrases(phrases);
  await app.open();
  await lesson.startLesson.click();
  await lesson.nextPhrase.click();
  await lesson.startPractising.click();
  await lesson.buildSentence(phrases[0].build_sentence);
  await expect(lesson.phraseStage('Build')).toContainText('Built it');

  await lesson.finishLater.click();
  await lesson.continueLesson.click();
  await expect(lesson.phrasesLine).toHaveText('Phrase 2 of 2 · Build');
});

test('Build passes in another accepted order, and a phrase without a build block keeps the example-based board', async ({
  app,
  lesson,
  tauri,
}) => {
  const spoken = phrases[0].build?.accepted[1] ?? '';
  tauri.dailyPhrases.withPhrases(phrases).hears(spoken);
  tauri.speech.grantMicrophone();
  await app.open();
  await lesson.startLesson.click();
  await lesson.nextPhrase.click();
  await lesson.startPractising.click();

  const build = lesson.phraseStage('Build');
  await expect(lesson.buildTile('desk')).toBeVisible();
  await lesson.buildSentence(spoken);
  await expect(build).toContainText('Built it');
  await expect(build).toContainText('Now say it aloud once.');
  await lesson.recordUse.click();
  await lesson.stopUse.click();
  await expect(build).toContainText(`You said: “${spoken}”`);
  const builds = (await tauri.calls('answer_daily_phrase')).filter(
    (call) => call.args.stage === 'build',
  );
  expect(builds).toHaveLength(1);
  await lesson.phraseNext.click();

  await expect(lesson.phrasesLine).toHaveText('Phrase 2 of 2 · Build');
  await expect(build).toContainText(`Tap the words in order. Meaning: ${phrases[1].meaning}`);
  await expect(lesson.buildWords.getByRole('button')).toHaveCount(
    phrases[1].build_sentence.split(' ').length,
  );
  await lesson.buildSentence(phrases[1].build_sentence);
  await expect(build).toContainText('Built it');
  await expect(build).not.toContainText('Also accepted');
});

test('a lesson step with no phrases says so and moves on to Talk', async ({
  app,
  lesson,
  tauri,
}) => {
  tauri.dailyPhrases.opensStepWithoutPhrases();
  await app.open();
  await lesson.startLesson.click();

  await expect(lesson.noPhrases).toBeVisible();
  await lesson.phraseNext.click();
  await expect(lesson.step('Talk')).toHaveAttribute('aria-current', 'step');
});

test('the lesson talk plans with the phrases, ticks the one said and shows Eva’s hint for the next', async ({
  app,
  lesson,
  talk,
  tauri,
}) => {
  prepareConversation(tauri);
  tauri.dailyPhrases.withPhrases(phrases);
  await app.open();
  await lesson.startLesson.click();
  await lesson.skipStep.click();

  await expect(lesson.step('Talk')).toHaveAttribute('aria-current', 'step');
  await expect(lesson.planTimer).toBeVisible();
  await expect(lesson.planPhrases).toContainText(phrases[0].phrase);
  await expect(lesson.planPhrases).toContainText(phrases[0].meaning);
  await expect(lesson.planPhrases).toContainText(phrases[0].examples[0]);
  await lesson.startTalk.click();

  const [started] = await tauri.calls('start_practice_session');
  expect(started.args.options).toMatchObject({ phrases_of_the_day: true });
  await expect(talk.phrasePins).toHaveAccessibleName('Phrases of the day, 0 of 2 used');
  await expect(talk.phraseHint).toHaveCount(0);

  await talk.composer.typeInsteadAndSend('We moved the card on the Kanban board.');
  await expect(talk.phrasePins).toHaveAccessibleName('Phrases of the day, 1 of 2 used');
  await expect(talk.phrasePins).toContainText(`${phrases[0].phrase}, used`);
  const usedPinLabel = await talk.phrasePin(phrases[0].phrase).boundingBox();
  expect(usedPinLabel?.height).toBeLessThanOrEqual(24);
  await expect(talk.phraseHint).toContainText(phrases[1].phrase);
});

test('a spoken Use answer can be edited before Check, and typing can switch back to voice', async ({
  app,
  lesson,
  tauri,
}) => {
  tauri.dailyPhrases.withPhrases(phrases).hears('We have a Canvas board in Jira.');
  tauri.speech.grantMicrophone();
  await app.open();
  await lesson.startLesson.click();
  await lesson.nextPhrase.click();
  await lesson.startPractising.click();
  await lesson.buildShowMe.click();
  await lesson.phraseNext.click();
  await lesson.buildShowMe.click();
  await lesson.phraseNext.click();
  await lesson.fillGap(phrases[0].gap.answer);
  await lesson.phraseNext.click();
  await lesson.fillGap(phrases[1].gap.answer);
  await lesson.phraseNext.click();

  await expect(lesson.phrasesLine).toHaveText('Phrase 1 of 2 · Use');
  await lesson.typeInstead.click();
  await expect(lesson.recordUse).toHaveCount(0);
  await lesson.speakInstead.click();
  await lesson.recordUse.click();
  await expect(lesson.stopUse).toBeEnabled();
  await lesson.stopUse.click();

  await expect(lesson.heardUse).toHaveValue('We have a Canvas board in Jira.');
  expect(await tauri.calls('answer_daily_phrase')).not.toContainEqual(
    expect.objectContaining({ args: expect.objectContaining({ stage: 'use' }) }),
  );
  await lesson.heardUse.fill('We have a Kanban board in Jira.');
  await lesson.useCheck.click();

  const use = lesson.phraseStage('Use');
  await expect(use).toContainText('You said: “We have a Kanban board in Jira.”');
  await expect(use).toContainText('You used it.');
  const answered = (await tauri.calls('answer_daily_phrase')).map((call) => call.args);
  expect(answered.filter((args) => args.stage === 'use')).toEqual([
    { position: 0, stage: 'use', answer: 'We have a Kanban board in Jira.', input: 'spoken' },
  ]);
});
