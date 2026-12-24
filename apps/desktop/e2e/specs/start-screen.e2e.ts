import { initialSession } from '../data/sessions';
import { expect, test } from '../fixtures';

test('Start offers one Talk to Eva button with the remembered choice and starts a Speak session', async ({
  app,
  start,
  talk,
  tauri,
}) => {
  await app.open();

  await expect(start.heading).toBeVisible();
  await expect(start.summary).toHaveText('Speak · Work & technology · 10 min');
  await expect(start.changeButton).toHaveAttribute('aria-expanded', 'false');
  await expect(start.changePanel).toHaveCount(0);
  await start.start();

  await expect(talk.openingQuestion).toBeVisible();
  expect(await tauri.session.lastOptions()).toMatchObject({
    topic_id: 'work_technology',
    duration_goal_seconds: 600,
    practice_mode: 'voice',
  });
});

test('Change opens the choices, picking Text chat and a topic starts that chat', async ({
  app,
  start,
  talk,
  tauri,
}) => {
  await app.open();
  await start.openChange();

  await expect(start.changeButton).toHaveText('Done');
  await expect(start.changeButton).toHaveAttribute('aria-expanded', 'true');
  await expect(start.changePanel).toContainText('How');
  await expect(start.changePanel).toContainText('Topic');
  await expect(start.changePanel).toContainText('Length');
  await start.chooseTextChat();
  await start.chooseTopic('Daily life');
  await start.chooseLength(15);
  await start.changeButton.click();
  await expect(start.changePanel).toHaveCount(0);
  await expect(start.summary).toHaveText('Text chat · Daily life · 15 min');
  await start.startTextChat();

  await expect(talk.openingQuestion).toBeVisible();
  expect(await tauri.session.lastOptions()).toMatchObject({
    topic_id: 'daily_life',
    duration_goal_seconds: 900,
    practice_mode: 'text_chat',
  });
});

test('the choice is remembered on the next visit', async ({ app, start }) => {
  await app.open();
  await start.chooseTextChat();
  await start.chooseTopic('Plans & stories');
  await start.chooseNoLimit();

  await app.reload();

  await expect(start.summary).toHaveText('Text chat · Plans & stories · No limit');
  await expect(start.startButton).toHaveCount(0);
  await expect(start.chatButton).toBeVisible();
});

test('Random topic inside Change starts with a random topic', async ({
  app,
  start,
  talk,
  tauri,
}) => {
  await app.open();
  await start.randomTopic();

  await expect(talk.openingQuestion).toBeVisible();
  expect(await tauri.session.lastOptions()).toMatchObject({ topic_id: 'random' });
});

test('an open conversation replaces the Talk to Eva button, the summary and Change', async ({
  app,
  start,
  tauri,
}) => {
  tauri.session.withOpenSession({ ...initialSession, active_duration_ms: 7 * 60_000 });
  await app.open();

  await expect(start.openConversation).toBeVisible();
  await expect(start.startButton).toHaveCount(0);
  await expect(start.changeButton).toHaveCount(0);
  await expect(start.summary).toHaveCount(0);
  await expect(start.otherPractice).toHaveCount(0);
});

test('a saved name appears in the greeting and a blank name leaves it unchanged', async ({
  app,
  start,
  tauri,
}) => {
  tauri.profile.with({ name: 'Oleksii' });
  await app.open();

  await expect(start.heading).toHaveText(/^Good (morning|afternoon|evening), Oleksii$/);
});

test('without a name the greeting stays as it was', async ({ app, start }) => {
  await app.open();

  await expect(start.heading).toHaveText(/^Good (morning|afternoon|evening)$/);
});

test('the name saved in Settings greets the learner on Start', async ({
  app,
  settings,
  start,
  tauri,
}) => {
  await app.open();
  await app.sidebar.openSettings();
  await settings.saveName('  Oleksii ');

  const saved = await tauri.calls('save_personal_profile');
  expect(saved[saved.length - 1]?.args).toMatchObject({ profile: { name: '  Oleksii ' } });
  await app.sidebar.openTalk();
  await expect(start.heading).toHaveText(/^Good (morning|afternoon|evening), Oleksii$/);
});

test('a name longer than forty characters is not saved', async ({ app, settings, tauri }) => {
  await app.open();
  await app.sidebar.openSettings();
  await settings.saveName('x'.repeat(41));

  await expect(app.alert).toContainText('Name must be 40 characters or fewer.');
  expect(await tauri.calls('save_personal_profile')).toHaveLength(0);
});

test('a session without a time limit starts, and Talk shows the time without a goal or bar', async ({
  app,
  start,
  talk,
  tauri,
}) => {
  await app.open();

  await start.chooseNoLimit();
  await start.start();

  await expect(talk.openingQuestion).toBeVisible();
  expect(await tauri.session.lastOptions()).toMatchObject({ duration_goal_seconds: null });
  expect((await tauri.session.activeSession())?.duration_goal_seconds).toBeNull();
  await expect(talk.sessionProgressLabel).toHaveText(/^\d\d:\d\d · Speak$/);
  await expect(talk.sessionTimeBar).toHaveCount(0);
});

test('a session with a goal still shows the goal and the bar in Talk', async ({
  app,
  start,
  talk,
}) => {
  await app.open();

  await start.chooseLength(5);
  await start.start();

  await expect(talk.sessionProgressLabel).toHaveText(/^\d\d:\d\d of 05:00 · Speak$/);
  await expect(talk.sessionTimeBar).toHaveCount(1);
});

test('the resume card of a no-limit session says how long it has run so far', async ({
  app,
  start,
  tauri,
}) => {
  tauri.session.withOpenSession({
    ...initialSession,
    duration_goal_seconds: null,
    active_duration_ms: 7 * 60_000,
  });
  await app.open();

  await expect(start.openConversation).toContainText('7 min so far');
  await expect(start.openConversation).not.toContainText('min left');
});

test('a session with a goal resumes with the minutes left', async ({ app, start, tauri }) => {
  tauri.session.withOpenSession({ ...initialSession, active_duration_ms: 7 * 60_000 });
  await app.open();

  await expect(start.openConversation).toContainText('3 min left');
});
