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
  await expect(progress.connectors).toContainText('Linking words you are adding');
  await expect(progress.connectors).toContainText('however');
  await expect(progress.connectors).toContainText('This week');
  await expect(progress.connectors).toContainText('1 of 3 conversations with it at least twice');
  await expect(progress.connectors).toContainText('instead');
  await expect(progress.connectors).toContainText('Done 3 Nov');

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
  await expect(progress.pace).toContainText('Your pace shows after a spoken conversation.');
  await expect(progress.tryRetell).toHaveCount(0);
});

test('Progress shows the speaking pace against the target and offers Retell 4/3/2 while it is under', async ({
  app,
  progress,
  retell,
  tauri,
}) => {
  tauri.progress.with(steadyProgress);
  tauri.retell.available();
  await app.open();

  await app.sidebar.openProgress();

  await expect(progress.pace).toContainText('Recent pace');
  await expect(progress.pace).toContainText('87');
  await expect(progress.pace).toContainText('Median of your last 5 conversations · target 120');
  await expect(progress.pace).toContainText('Latest 4 Nov');
  await expect(progress.pace).toContainText('33 words per minute under your target');
  await expect(
    progress
      .sparkline(progress.pace, 'Words per minute, conversation by conversation')
      .locator('[data-point="true"]'),
  ).toHaveCount(4);

  await progress.paceTarget(100).click();

  await expect(progress.pace).toContainText('13 words per minute under your target');
  expect(await tauri.calls('set_pace_target')).toEqual([
    { command: 'set_pace_target', args: { wordsPerMinute: 100 } },
  ]);

  await progress.tryRetell.click();

  await expect(retell.heading).toBeVisible();
});

test('Progress drops the Retell offer once the pace reaches the target', async ({
  app,
  progress,
  tauri,
}) => {
  tauri.progress.with({
    ...steadyProgress,
    pace: { ...steadyProgress.pace, target: 80, is_below_target: false },
  });
  await app.open();

  await app.sidebar.openProgress();

  await expect(progress.pace).toContainText('At your target. Keep talking.');
  await expect(progress.tryRetell).toHaveCount(0);
});
