import { daysAgo, spokenToday } from '../data/activity';
import { steadyProgress } from '../data/progress';
import { expect, test } from '../fixtures';

test('the sidebar shows the last 30 days on every screen and Progress → opens Progress', async ({
  app,
  page,
  progress,
  start,
  tauri,
}) => {
  await page.setViewportSize({ width: 1400, height: 900 });
  tauri.activity.with([spokenToday, daysAgo(3, 8), daysAgo(40, 9)]);
  tauri.progress.with(steadyProgress);
  await app.open();

  const block = app.sidebar.progressBlock;
  await expect(start.heading).toBeVisible();
  await expect(block).toBeVisible();
  await expect(block).toContainText('Last 30 days');
  await expect(block).toContainText(/Spoken this week · \d+ min/);
  await expect(block).toContainText('Mistakes per 100 words · 6.5 → 2.4');
  await expect(block).toContainText('Words used on your own · 7');
  await expect(block.locator('[aria-hidden="true"] > span')).toHaveCount(30);
  await expect(block).not.toContainText(/streak/i);

  await app.sidebar.openMistakes();
  await expect(block).toBeVisible();
  await app.sidebar.openProgressFromBlock();
  await expect(progress.heading).toBeVisible();
});

test('a rising mistake rate is shown without the ok colour', async ({ app, page, tauri }) => {
  await page.setViewportSize({ width: 1400, height: 900 });
  tauri.progress.with({
    ...steadyProgress,
    mistakes: {
      ...steadyProgress.mistakes,
      per_100_words: [2, null, 3, null, null, null, null, 5],
    },
  });
  await app.open();

  const rate = app.sidebar.progressBlock.getByText('2 → 5');
  await expect(rate).toBeVisible();
  await expect(rate).not.toHaveClass(/text-ok-text/);
});

test('the block yields to a short window so nothing overflows', async ({
  app,
  page,
  start,
  tauri,
}) => {
  tauri.activity.with([spokenToday]);
  await page.setViewportSize({ width: 1200, height: 640 });
  await app.open();

  await expect(start.heading).toBeVisible();
  await expect(app.sidebar.progressBlock).toBeHidden();
  const scrolls = await page
    .getByRole('navigation', { name: 'Main' })
    .evaluate((nav) => nav.scrollHeight > nav.clientHeight);
  expect(scrolls).toBe(false);
});

test('the block fits without scrolling at the shortest height that shows it', async ({
  app,
  page,
  start,
  tauri,
}) => {
  tauri.activity.with([spokenToday]);
  await page.setViewportSize({ width: 1400, height: 761 });
  await app.open();

  await expect(start.heading).toBeVisible();
  await expect(app.sidebar.progressBlock).toBeVisible();
  const scrolls = await page
    .getByRole('navigation', { name: 'Main' })
    .evaluate((nav) => nav.scrollHeight > nav.clientHeight);
  expect(scrolls).toBe(false);
});
