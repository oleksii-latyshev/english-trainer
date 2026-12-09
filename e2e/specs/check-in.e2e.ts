import { focusOverview, quietOverview } from '../data/check-in';
import { expect, test } from '../fixtures';

test('the panel lists the kinds that apply and hides the empty ones', async ({ panel, tauri }) => {
  tauri.checkIn.with(focusOverview);
  tauri.review.withDuePhrase();
  await panel.open();

  await expect(panel.heading).toBeVisible();
  await expect(panel.smallTalk).toContainText('About 2 minutes with Eva');
  await expect(panel.construction).toContainText('It turns out (that) …');
  await expect(panel.dueToday).toContainText('1 phrase or mistake');
  await expect(panel.focus).toContainText('Subject-verb agreement');
});

test('Due today and Your focus are hidden when there is nothing', async ({ panel, tauri }) => {
  tauri.checkIn.with(quietOverview);
  await panel.open();

  await expect(panel.smallTalk).toBeVisible();
  await expect(panel.dueToday).toHaveCount(0);
  await expect(panel.focus).toHaveCount(0);
});

test('a sentence that uses the construction is saved and finishes the check-in', async ({
  panel,
  tauri,
}) => {
  tauri.speech.grantMicrophone();
  tauri.checkIn.hearing('It turns out the deploy was fine.');
  await panel.open();
  await panel.construction.click();
  await expect(panel.card('Means')).toContainText("didn't expect");

  await panel.answerAloud();

  await expect(panel.card('Saved to Memory')).toContainText('It turns out the deploy was fine.');
  expect(await tauri.calls('try_construction')).toEqual([
    expect.objectContaining({
      args: { construction_id: 'it_turns_out', sentence: 'It turns out the deploy was fine.' },
    }),
  ]);
  await expect.poll(async () => (await tauri.calls('finish_check_in')).length).toBe(1);
});

test('a sentence without it asks for one more try and does not finish the check-in', async ({
  panel,
  tauri,
}) => {
  tauri.speech.grantMicrophone();
  tauri.checkIn.hearing('The deploy was fine.');
  await panel.open();
  await panel.construction.click();

  await panel.answerAloud();

  await expect(panel.card('Try again')).toContainText('Not quite — try once more with');
  await expect(panel.startSpeaking).toBeVisible();
  expect(await tauri.calls('finish_check_in')).toHaveLength(0);
});

test('Snooze and Not now go to Rust', async ({ panel, tauri }) => {
  await panel.open();
  await panel.construction.click();

  await panel.snooze.click();
  await expect.poll(async () => (await tauri.calls('snooze_check_ins')).length).toBe(1);
  await expect.poll(async () => (await tauri.calls('hide_check_in_panel')).length).toBe(1);

  await panel.notNow.click();
  await expect.poll(async () => (await tauri.calls('hide_check_in_panel')).length).toBe(2);
});

test('small talk starts a two-minute voice session and finishing offers the Debrief', async ({
  panel,
  tauri,
}) => {
  tauri.speech.grantMicrophone();
  tauri.checkIn.hearing('I use my editor all day.');
  await panel.open();
  await panel.smallTalk.click();

  await expect(panel.conversation).toContainText('What is one tool that makes your work easier?');
  const [start] = await tauri.calls('start_practice_session');
  expect(start.args.options).toMatchObject({
    topic_id: 'daily_life',
    duration_goal_seconds: 120,
    practice_mode: 'voice',
  });
  expect(start.args.options).not.toHaveProperty('steer_to_rule');

  await panel.answerAloud();
  await expect(panel.conversation).toContainText('I use my editor all day.');
  await expect(panel.conversation).toContainText('That sounds useful.');

  await panel.finish.click();
  await expect(panel.debrief).toBeVisible();
  await expect.poll(async () => (await tauri.calls('finish_check_in')).length).toBe(1);
  await panel.debrief.click();
  expect(await tauri.calls('open_in_main_window')).toEqual([
    expect.objectContaining({ args: { path: '/conversations/41' } }),
  ]);
});

test('talking about the focus rule asks Rust to steer toward it', async ({ panel, tauri }) => {
  tauri.checkIn.with(focusOverview);
  await panel.open();
  await panel.focus.click();
  await expect(panel.card('Practising')).toContainText('The verb agrees');
  await panel.talkForTwoMinutes.click();

  await expect(panel.conversation).toBeVisible();
  const [start] = await tauri.calls('start_practice_session');
  expect(start.args.options).toMatchObject({ steer_to_rule: true, duration_goal_seconds: 120 });
});

test('small talk does not start while a conversation is open in the app', async ({
  panel,
  tauri,
}) => {
  tauri.session.withOpenSession({
    session_id: 41,
    opening_question: 'What is one tool that makes your work easier?',
    turn_count: 1,
    target_turns: 8,
    retry_evidence: [],
    topic_id: 'daily_life',
    topic_label: 'Daily life',
    topic_custom: null,
    duration_goal_seconds: 600,
    active_duration_ms: 1000,
    started_at: 1_800_000_000_000,
    is_clock_running: false,
    practice_mode: 'voice',
    practice_phase: 'speaking',
    written_turn_count: 0,
    spoken_turn_count: 1,
    is_mistake_practice: false,
    interview: null,
    role_play: null,
  });
  await panel.open();
  await panel.smallTalk.click();

  await expect(panel.text("You're in a conversation in the app")).toBeVisible();
  expect(await tauri.calls('start_practice_session')).toHaveLength(0);
});

test('a due phrase is answered aloud and moves the review schedule', async ({ panel, tauri }) => {
  tauri.speech.grantMicrophone();
  tauri.review.withDuePhrase();
  tauri.checkIn.hearing('We can find a compromise.');
  await panel.open();
  await panel.dueToday.click();
  await expect(panel.text('Agree on a solution.')).toBeVisible();

  await panel.answerAloud();

  await expect(panel.card('You said')).toContainText('We can find a compromise.');
  await expect(panel.text('Remembered')).toBeVisible();
  await expect(panel.text('Next review in 2 days, same as in Memory.')).toBeVisible();
  expect(await tauri.review.calls()).toContain('submit_memory_recall');
  await expect.poll(async () => (await tauri.calls('finish_check_in')).length).toBe(1);
});

test('Settings › Check-ins saves each change', async ({ app, settings, tauri }) => {
  await app.open();
  await app.sidebar.openSettings();

  await settings.nudgeMe.click();
  await expect.poll(async () => (await tauri.calls('save_check_in_settings')).length).toBe(1);
  await settings.howOften('3 hours').click();
  await settings.onlyWeekdays.click();
  await settings.quietFrom.fill('21:30');

  await expect
    .poll(async () => (await tauri.calls('save_check_in_settings')).pop()?.args)
    .toEqual({
      settings: {
        nudges: true,
        every: 'three_hours',
        quiet_from_minute: 21 * 60 + 30,
        quiet_to_minute: 8 * 60,
        weekdays_only: false,
      },
    });
});
