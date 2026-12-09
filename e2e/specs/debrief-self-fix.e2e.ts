import { debriefConversation } from '../data/debrief';
import { tenseFix } from '../data/self-fix';
import { wrapupSummary } from '../data/wrapup';
import { expect, test } from '../fixtures';
import type { FakeBackend } from '../fixtures/tauri';
import type { App } from '../pages/app';
import type { StartPage } from '../pages/start-page';
import type { TalkPage } from '../pages/talk-page';
import type { WrapupPage } from '../pages/wrapup-page';

type Screens = {
  app: App;
  start: StartPage;
  talk: TalkPage;
  wrapup: WrapupPage;
  tauri: FakeBackend;
};

async function openDebrief({ app, start, talk, wrapup, tauri }: Screens) {
  const { session, dialogue } = debriefConversation();
  tauri.coaching.available();
  tauri.selfFix.offering(tenseFix);
  tauri.session.withOpenSession(session, dialogue);
  tauri.wrapup.finishingWith(wrapupSummary());
  await app.open();
  await start.continueSession();
  await talk.finish();
  await expect(wrapup.heading).toBeVisible();
}

const fixField = (wrapup: Screens['wrapup']) =>
  wrapup.debrief.getByRole('textbox', { name: 'Your fixed sentence' });

test('the Debrief asks you to fix your own sentence first and hides the rest of the card', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  await openDebrief({ app, start, talk, wrapup, tauri });

  const fix = wrapup.debrief.getByRole('region', { name: 'Fix it yourself' });
  await expect(fix).toBeVisible();
  await expect(fix).toContainText('Tense');
  await expect(fix).toContainText(tenseFix.hint.line);
  await expect(fix).toContainText(tenseFix.context?.after ?? '');
  await expect(fix.locator('mark')).toHaveText(['work', 'in']);
  await expect(fix).not.toContainText(tenseFix.corrected);
  await expect(fixField(wrapup)).toHaveValue(tenseFix.said);
  await expect(fix.getByRole('button', { name: 'Check' })).toBeVisible();
  await expect(fix.getByRole('button', { name: 'Say it', exact: true })).toBeVisible();
  await expect(fix.getByRole('button', { name: 'Show me' })).toBeVisible();
  await expect(wrapup.review(1)).toHaveCount(0);
  await expect(wrapup.debrief.getByRole('button', { name: 'Say it again' })).toHaveCount(0);
});

test('a correct first fix shows the outcome on top, the usual card below and the stronger pass', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  await openDebrief({ app, start, talk, wrapup, tauri });

  await fixField(wrapup).fill(tenseFix.corrected);
  await wrapup.debrief.getByRole('button', { name: 'Check' }).click();

  const outcome = wrapup.debrief.getByRole('region', { name: 'Your fix' });
  await expect(outcome).toContainText('You fixed it yourself.');
  await expect(outcome).toContainText(tenseFix.explanation);
  await expect(outcome).toContainText(tenseFix.contrast[1].sentence);
  await expect(outcome).toContainText(
    'Counts as a stronger pass · moves to step 2 of 4 in Mistakes',
  );
  await expect(wrapup.review(1)).toContainText('I have worked there for two years.');
  await expect(wrapup.review(1).getByRole('button', { name: 'Say it again' })).toBeVisible();
  await expect(wrapup.debrief.getByRole('region', { name: 'Fix it yourself' })).toHaveCount(0);
  const calls = await tauri.calls('answer_debrief_self_fix');
  expect(calls.map((call) => call.args)).toEqual([
    { sessionId: expect.any(Number), sequence: 1, answer: tenseFix.corrected, input: 'typed' },
  ]);
});

test('a missed fix shows what you wrote against the version to keep, without a stronger pass', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  await openDebrief({ app, start, talk, wrapup, tauri });

  await fixField(wrapup).fill('I worked in there');
  await wrapup.debrief.getByRole('button', { name: 'Check' }).click();

  const outcome = wrapup.debrief.getByRole('region', { name: 'Your fix' });
  await expect(outcome).toContainText('Not quite — here is the version to keep.');
  await expect(outcome).toContainText('You wrote:');
  await expect(outcome.locator('s')).toHaveText('in');
  await expect(outcome).toContainText('Keep:');
  await expect(outcome).toContainText(tenseFix.corrected);
  await expect(outcome).not.toContainText('stronger pass');
  await expect(wrapup.review(1)).toBeVisible();
});

test('Show me gives the version to keep without a typed diff or a stronger pass', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  await openDebrief({ app, start, talk, wrapup, tauri });

  await wrapup.debrief.getByRole('button', { name: 'Show me' }).click();

  const outcome = wrapup.debrief.getByRole('region', { name: 'Your fix' });
  await expect(outcome).toContainText('Here is the version to keep.');
  await expect(outcome).toContainText(tenseFix.corrected);
  await expect(outcome).not.toContainText('You wrote:');
  await expect(outcome).not.toContainText('stronger pass');
  await expect(wrapup.review(1)).toBeVisible();
  const calls = await tauri.calls('answer_debrief_self_fix');
  expect(calls.map((call) => call.args)).toEqual([
    { sessionId: expect.any(Number), sequence: 1, answer: null, input: 'typed' },
  ]);
});

test('an answer without a stored mistake shows the card as before', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  const { session, dialogue } = debriefConversation();
  tauri.coaching.available();
  tauri.session.withOpenSession(session, dialogue);
  tauri.wrapup.finishingWith(wrapupSummary());
  await app.open();
  await start.continueSession();
  await talk.finish();

  await expect(wrapup.review(1)).toContainText('I have worked there for two years.');
  await expect(wrapup.debrief.getByRole('region', { name: 'Fix it yourself' })).toHaveCount(0);
});
