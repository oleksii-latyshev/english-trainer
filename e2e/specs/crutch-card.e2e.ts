import { calmCrutchCard, crutchCard } from '../data/crutch';
import { debriefConversation } from '../data/debrief';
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

async function openSummary({ app, start, talk, wrapup, tauri }: Screens) {
  const { session, dialogue } = debriefConversation();
  tauri.coaching.available();
  tauri.session.withOpenSession(session, dialogue);
  tauri.wrapup.finishingWith(wrapupSummary());
  await app.open();
  await start.continueSession();
  await talk.finish();
  await wrapup.next();
  await wrapup.next();
  await wrapup.next();
  await expect(wrapup.summary).toBeVisible();
}

test('the summary shows the phrase of the week with its trend, replacements and own sentence', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  tauri.crutch.showing(crutchCard);
  await openSummary({ app, start, talk, wrapup, tauri });

  const card = wrapup.crutchCard;
  await expect(card).toContainText('since 1 Dec');
  await expect(card).toContainText('“when we speak about”');
  await expect(card).toContainText('6 times today');
  await expect(card).toContainText('13 → 15 → 12 → 7 → 6 in your last five talks');
  await expect(card).toContainText('Copies Russian “когда речь идёт о”');
  await expect(card).toContainText('Say instead');
  await expect(card).toContainText('on the topic of');
  await expect(card).toContainText('In your answer');
  await expect(card).toContainText('Yes, when we speak about work, I like my team.');
  await expect(card).toContainText('Yes, on the topic of work, I like my team.');
  await expect(card).toContainText('Lock it in drills it next.');
});

test('a conversation without the phrase says how many more calm ones finish it', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  tauri.crutch.showing(calmCrutchCard);
  await openSummary({ app, start, talk, wrapup, tauri });

  await expect(wrapup.crutchCard).toContainText(
    'Not once today — 2 more conversations like this and it is done.',
  );
});

test('the summary has no phrase card when Rust finds no target', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  await openSummary({ app, start, talk, wrapup, tauri });

  await expect(wrapup.crutchCard).toHaveCount(0);
});
