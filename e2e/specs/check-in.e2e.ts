import {
  editorQuestionOverview,
  focusOnOverview,
  focusOverview,
  quietOverview,
  sayItPrompts,
  selfTalkSpoken,
  twoSelfTalkFixes,
} from '../data/check-in';
import { expect, test } from '../fixtures';

test('home shows the phrase of the hour, Say it in English and the rows that apply', async ({
  panel,
  tauri,
}) => {
  tauri.checkIn.with(focusOverview);
  tauri.review.withDuePhrase();
  await panel.open();

  await expect(panel.phraseLabel).toHaveText('Phrase of the hour · 14:00');
  await expect(panel.text("You found out something you didn't expect.")).toBeVisible();
  await expect(panel.text('the key was wrong.')).toBeVisible();
  await expect(panel.sayIt).toBeVisible();
  await expect(panel.dueToday).toContainText('1 phrase to recall');
  await expect(panel.focus).toContainText('Subject-verb agreement');
  await expect(panel.selfTalk).toContainText('Say what you are doing');
  await expect(panel.smallTalk).toContainText('About 2 minutes with Eva');
  await expect(panel.footer).toContainText('Prompts on · next one at a break');
});

test('Due today and Your focus are hidden when there is nothing', async ({ panel, tauri }) => {
  tauri.checkIn.with(quietOverview);
  await panel.open();

  await expect(panel.smallTalk).toBeVisible();
  await expect(panel.dueToday).toHaveCount(0);
  await expect(panel.focus).toHaveCount(0);
});

test('Say it in English opens the say-it card for the phrase of the hour', async ({
  panel,
  tauri,
}) => {
  tauri.checkIn.askingToSayIt(sayItPrompts);
  await panel.open();
  await panel.sayIt.click();

  await expect(panel.text('Я сегодня устал, однако продолжаю работать.')).toBeVisible();
  await expect(panel.text('Say it in English', { exact: true })).toBeVisible();
  expect(await tauri.calls('next_say_it_prompt')).toEqual([
    expect.objectContaining({ args: { phrase: 'It turns out (that) …' } }),
  ]);

  await panel.back.click();
  await expect(panel.phraseLabel).toBeVisible();
});

test('self-talk sends the minute to Rust and shows the fixes saved for review', async ({
  panel,
  tauri,
}) => {
  tauri.speech.grantMicrophone();
  tauri.checkIn.hearing(selfTalkSpoken).findingFixes(twoSelfTalkFixes);
  await panel.open();
  await panel.selfTalk.click();
  await expect(panel.text('What are you doing right now?')).toBeVisible();

  await panel.startSpeaking.click();
  await expect(panel.countdown).toBeVisible();
  await panel.sendAnswer();

  const first = panel.card('Fix');
  await expect(first).toContainText('You said: “I explain the team what changed”');
  await expect(first).toContainText('Explain takes to before the person');
  await expect(first).toContainText('Copies Russian “объясняю команде”');
  await expect(first).toContainText('I explain to the team what changed.');
  await expect(panel.text('1 more saved to Mistakes for review.')).toBeVisible();
  expect(await tauri.calls('self_talk_check_in')).toEqual([
    expect.objectContaining({ args: { transcript: selfTalkSpoken } }),
  ]);

  await panel.openMistakes.click();
  await expect
    .poll(async () => (await tauri.calls('open_in_main_window')).map((call) => call.args))
    .toEqual([{ path: '/mistakes' }]);
});

test('the question chosen for the self-talk prompt leads the panel and the answer runs self-talk', async ({
  panel,
  tauri,
}) => {
  const question = editorQuestionOverview.self_talk_question ?? '';
  tauri.speech.grantMicrophone();
  tauri.checkIn.with(editorQuestionOverview).hearing(selfTalkSpoken).findingFixes(twoSelfTalkFixes);
  await panel.open();
  await expect(panel.selfTalk).toContainText(question);
  await panel.selfTalk.click();
  await expect(panel.text(question, { exact: false })).toBeVisible();

  await panel.startSpeaking.click();
  await panel.sendAnswer();

  await expect(panel.card('Fix')).toBeVisible();
  expect(await tauri.calls('self_talk_check_in')).toEqual([
    expect.objectContaining({ args: { transcript: selfTalkSpoken } }),
  ]);
});

test('self-talk with nothing to fix says so', async ({ panel, tauri }) => {
  tauri.speech.grantMicrophone();
  tauri.checkIn.hearing('I am writing tests for the new endpoint.').findingFixes({ fixes: [] });
  await panel.open();
  await panel.selfTalk.click();

  await panel.answerAloud();

  await expect(panel.text('That sounded natural.')).toBeVisible();
});

test('a failed self-talk review keeps the words and offers Try again', async ({ panel, tauri }) => {
  tauri.speech.grantMicrophone();
  tauri.checkIn.hearing(selfTalkSpoken);
  await panel.open();
  await panel.selfTalk.click();

  await panel.answerAloud();

  await expect(panel.text("Eva couldn't look at this one.")).toBeVisible();
  await panel.tryAgain.click();
  await expect
    .poll(async () => (await tauri.calls('self_talk_check_in')).map((call) => call.args))
    .toEqual([{ transcript: selfTalkSpoken }, { transcript: selfTalkSpoken }]);
});

test('Busy 1 h snoozes, the footer names the time and Resume undoes it', async ({
  panel,
  tauri,
}) => {
  await panel.open();
  await expect(panel.footer).toContainText('Prompts on · next one at a break');

  await panel.busy.click();
  await expect.poll(async () => (await tauri.calls('snooze_check_ins')).length).toBe(1);
  await expect(panel.footer).toContainText(/Quiet until \d\d:\d\d \(Busy\)/);
  await expect(panel.busy).toHaveCount(0);

  await panel.resume.click();
  await expect.poll(async () => (await tauri.calls('resume_check_ins')).length).toBe(1);
  await expect(panel.footer).toContainText('Prompts on · next one at a break');
});

test('Focus is explained as a calm notice without a button', async ({ panel, tauri }) => {
  tauri.checkIn.with(focusOnOverview);
  await panel.open();

  await expect(
    panel.text('Focus is on, so prompts wait. Everything here still works.'),
  ).toBeVisible();
  await expect(panel.busy).toHaveCount(0);
  await expect(panel.resume).toHaveCount(0);
});

test('Escape puts the panel off', async ({ panel, tauri }) => {
  await panel.open();
  await panel.page.keyboard.press('Escape');

  await expect.poll(async () => (await tauri.calls('hide_check_in_panel')).length).toBe(1);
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
  await expect(panel.text('Subject-verb agreement')).toBeVisible();
  await expect(panel.text('The verb agrees', { exact: false })).toBeVisible();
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
    phrases: [],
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
  await settings.howOften('Often').click();
  await settings.onlyWeekdays.click();
  await expect(settings.askAboutTheApp).not.toBeChecked();
  await settings.askAboutTheApp.click();
  await settings.showAsCard.click();
  await settings.quietFrom.fill('21:30');

  await expect
    .poll(async () => (await tauri.calls('save_check_in_settings')).pop()?.args)
    .toEqual({
      settings: {
        nudges: true,
        per_day: 'often',
        quiet_from_minute: 21 * 60 + 30,
        quiet_to_minute: 8 * 60,
        weekdays_only: false,
        app_kind_questions: true,
        card: true,
      },
    });
});
