import { expect, test } from '../fixtures';

test('a signed-out Claude Code shows how to sign in on Start and clears after Check again', async ({
  app,
  page,
  start,
  tauri,
}) => {
  tauri.claudeLogin.signedOut();
  await app.open();

  const notice = page.getByRole('status').filter({ hasText: 'Claude Code is not signed in' });
  await expect(start.heading).toBeVisible();
  await expect(notice).toBeVisible();
  await expect(notice).toContainText('Talking still works');
  await expect(notice.getByText('claude auth login')).toBeVisible();
  await expect(notice.getByRole('button', { name: 'Copy' })).toBeVisible();
  await expect(start.startButton).toBeEnabled();

  await tauri.claudeLogin.signIn();
  await notice.getByRole('button', { name: 'Check again' }).click();

  await expect(notice).toHaveCount(0);
});

test('a signed-in Claude Code shows no notice', async ({ app, page, start }) => {
  await app.open();

  await expect(start.heading).toBeVisible();
  await expect(page.getByText('Claude Code is not signed in')).toHaveCount(0);
});
