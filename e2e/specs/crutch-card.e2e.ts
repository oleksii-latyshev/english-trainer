import {
  answerShape,
  connectorCard,
  doneConnectorCard,
  unusedConnectorCard,
} from '../data/answer-shape';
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

test('the summary shows the shape of one answer with chips, a summary and four reshaped lines', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  tauri.crutch.showingShape(answerShape);
  await openSummary({ app, start, talk, wrapup, tauri });

  const card = wrapup.shapeCard;
  await expect(card).toContainText('Shape of one answer');
  await expect(card).toContainText('✓ Point');
  await expect(card).toContainText('Reason buried');
  await expect(card).toContainText('No example');
  await expect(card).toContainText('No wrap-up');
  await expect(card).toContainText('Your point is clear, but your reasons run together');
  await expect(card).toContainText('You said');
  await expect(card).toContainText('Do you prefer working from home or from the office?');
  await expect(card).toContainText('my cat is there.');
  await expect(card).toContainText('The same answer, reshaped');
  await expect(card).toContainText('I prefer working from home.');
  await expect(card).toContainText('I can focus more, and I do not lose time on the way to work.');
  await expect(card).toContainText('For example, my cat is there, which makes me calm.');
  await expect(card).toContainText('So, overall, home works better for me.');
});

test('the summary shows the linking word of the week with its count, trend and an example', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  tauri.crutch.showingConnector(connectorCard);
  await openSummary({ app, start, talk, wrapup, tauri });

  const card = wrapup.connectorCard;
  await expect(card).toContainText('since 8 Dec');
  await expect(card).toContainText('however');
  await expect(card).toContainText('2 times today · aim 2');
  await expect(card).toContainText('0 → 1 → 0 → 1 → 2 in your last five talks');
  await expect(card).toContainText('It joins two ideas that pull in different directions.');
  await expect(card).toContainText('Try: I like the office; however, I focus better at home.');
  await expect(card).toContainText('1 of 3 conversations with it at least twice');
  await expect(card).not.toContainText('Not yet today');
});

test('a conversation without the linking word asks for it twice next time', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  tauri.crutch.showingConnector(unusedConnectorCard);
  await openSummary({ app, start, talk, wrapup, tauri });

  await expect(wrapup.connectorCard).toContainText('0 times today · aim 2');
  await expect(wrapup.connectorCard).toContainText('Not yet today. Use it twice next time.');
});

test('a linking word used often enough is done', async ({ app, start, talk, wrapup, tauri }) => {
  tauri.crutch.showingConnector(doneConnectorCard);
  await openSummary({ app, start, talk, wrapup, tauri });

  await expect(wrapup.connectorCard).toContainText('Done. It is part of how you speak now.');
  await expect(wrapup.connectorCard).not.toContainText('Try:');
});

test('the summary has no shape or linking word card when there is nothing to show', async ({
  app,
  start,
  talk,
  wrapup,
  tauri,
}) => {
  await openSummary({ app, start, talk, wrapup, tauri });

  await expect(wrapup.shapeCard).toHaveCount(0);
  await expect(wrapup.connectorCard).toHaveCount(0);
});
