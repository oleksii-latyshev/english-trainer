import { expect, test } from '../fixtures';

test('connects Notion with a token and disconnects again', async ({ app, settings }) => {
  await app.open();
  await app.sidebar.openSettings();

  await settings.notionToken.fill('ntn_example_token');
  await settings.connectNotion.click();

  await expect(settings.notionPage).toBeVisible();
  await settings.syncNotion.click();
  await settings.disconnectNotion.click();

  await expect(settings.notionToken).toBeVisible();
  await expect(settings.notionPage).toHaveCount(0);
});

test('a rejected Notion token says why and stays disconnected', async ({ app, settings }) => {
  await app.open();
  await app.sidebar.openSettings();

  await settings.notionToken.fill('wrong-token');
  await settings.connectNotion.click();

  await expect(settings.notionProblem).toContainText('no longer works');
  await expect(settings.notionToken).toHaveValue('wrong-token');
});
