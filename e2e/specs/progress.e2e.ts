import { emptyProgress, steadyProgress } from '../data/progress';
import { expect, test } from '../fixtures';

test('Progress shows the weekly trends with real examples and leaves empty weeks as gaps', async ({
  app,
  progress,
  tauri,
}) => {
  tauri.progress.with(steadyProgress);
  await app.open();

  await app.sidebar.openProgress();

  await expect(progress.heading).toBeVisible();
  await expect(progress.mistakes).toContainText('2.4');
  await expect(progress.mistakes).toContainText('per 100 words');
  await expect(progress.mistakes).toContainText('Easier lately');
  await expect(progress.mistakes).toContainText('Articles');
  await expect(progress.mistakes).toContainText('“I bought car yesterday”');
  await expect(progress.mistakes.getByLabel('Before')).toContainText('“I bought car yesterday”');
  await expect(progress.mistakes.getByLabel('Before')).toContainText('15 Sep');
  await expect(progress.mistakes.getByLabel('After')).toContainText(
    '“I bought a new car last week”',
  );
  await expect(progress.mistakes.getByLabel('After')).toContainText('4 Nov');
  await expect(progress.mistakes).toContainText('Still comes back');
  await expect(progress.mistakes).toContainText('Prepositions');
  await expect(progress.ownSpeech).toContainText('Used figure out on 3 Nov');
  await expect(progress.ownSpeech).toContainText('Used carry on on 28 Oct');
  await expect(progress.ownSpeech).toContainText('Used most of on 15 Oct');
  await expect(progress.speaking).toContainText('24');
  await expect(progress.speaking).toContainText('23.5');
  await expect(progress.everydayWords).toContainText('“really”');
  await expect(progress.everydayWords).toContainText('“very”');
  await expect(progress.crutches).toContainText('“when we speak about”');
  await expect(progress.crutches).toContainText('This week');
  await expect(progress.crutches).toContainText('1 of 3 calm conversations so far');
  await expect(progress.crutches).toContainText('“a little bit”');
  await expect(progress.crutches).toContainText('Done 3 Nov');

  const mistakeLine = progress.sparkline(progress.mistakes, 'Mistakes per 100 words, week by week');
  await expect(mistakeLine.locator('[data-point="true"]')).toHaveCount(6);
  await expect(mistakeLine.locator('[data-gap="true"]')).toHaveCount(2);
});

test('Progress keeps the earlier wording with its more natural form while there is no later correct answer', async ({
  app,
  progress,
  tauri,
}) => {
  const improved = steadyProgress.mistakes.improved;
  if (!improved) throw new Error('steadyProgress needs an improved rule');
  tauri.progress.with({
    ...steadyProgress,
    mistakes: { ...steadyProgress.mistakes, improved: { ...improved, after: null } },
  });
  await app.open();

  await app.sidebar.openProgress();

  await expect(progress.mistakes).toContainText('“I bought a car yesterday”');
  await expect(progress.mistakes.getByLabel('After')).toHaveCount(0);
});

test('Progress with no conversations yet shows calm empty text, not zeros', async ({
  app,
  progress,
  tauri,
}) => {
  tauri.progress.with(emptyProgress);
  await app.open();

  await app.sidebar.openProgress();

  await expect(progress.heading).toBeVisible();
  await expect(progress.mistakes).toContainText('No conversations in these weeks yet.');
  await expect(progress.mistakes.getByRole('img')).toHaveCount(0);
  await expect(progress.everydayWords).toContainText('No everyday word stands out yet');
});
