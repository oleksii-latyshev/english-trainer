import { sayItPrompts, selfTalkSpoken, twoSelfTalkFixes } from '../data/check-in';
import { expect, test } from '../fixtures';

const CUE = 'Я сегодня устал, однако продолжаю работать.';

test('a typed miss says why, Say it again passes and the result stays until Done', async ({
  card,
  tauri,
}) => {
  tauri.checkIn.askingToSayIt(sayItPrompts);
  await card.open();
  await card.offer('construction');
  await expect(card.text(CUE)).toBeVisible();
  await expect(card.text('Say it in English')).toBeVisible();
  await expect(card.text('however')).toBeVisible();
  await expect(card.sayIt).toBeVisible();

  await card.typeInstead.click();
  await expect(card.typedAnswer).toBeFocused();
  await card.typedAnswer.fill('I am tired but I keep working.');
  await card.typedAnswer.press('Enter');

  await expect(card.text('Almost — one fix')).toBeVisible();
  await expect(card.region('More natural')).toContainText(
    'I am tired today; however, I keep working.',
  );
  expect(await tauri.calls('take_check_in_card_keyboard')).toEqual([
    expect.objectContaining({ args: { wanted: false } }),
    expect.objectContaining({ args: { wanted: true } }),
    expect.objectContaining({ args: { wanted: false } }),
  ]);

  await card.sayItAgain.click();
  await card.typeInstead.click();
  await card.typedAnswer.fill('I am tired; however, I keep working.');
  await card.typedAnswer.press('Enter');

  await expect(card.text('You used')).toBeVisible();
  await expect(card.done).toBeVisible();
  expect(await tauri.calls('dismiss_check_in_card')).toHaveLength(0);
  expect(await tauri.calls('ignore_check_in')).toHaveLength(0);

  await card.done.click();
  await expect.poll(async () => (await tauri.calls('dismiss_check_in_card')).length).toBe(1);
  expect(await tauri.calls('finish_check_in')).not.toHaveLength(0);
  expect(await tauri.calls('put_off_check_in')).toHaveLength(0);
});

test('one minute about now records, shows the fix and leaves on Done', async ({ card, tauri }) => {
  tauri.speech.grantMicrophone();
  tauri.checkIn.hearing(selfTalkSpoken).findingFixes(twoSelfTalkFixes);
  await card.open();
  await card.offer('self_talk');
  await expect(card.text('One minute about now')).toBeVisible();
  await expect(card.text('What are you doing right now?')).toBeVisible();
  await expect(card.typeInstead).toHaveCount(0);

  await card.answerAloud(card.talkForAMinute);

  await expect(card.text('1 more saved to Mistakes for review.')).toBeVisible();
  await card.done.click();
  await expect.poll(async () => (await tauri.calls('dismiss_check_in_card')).length).toBe(1);
});

test('the cross puts the card off, Undo brings it back and nothing was sent', async ({
  card,
  tauri,
}) => {
  tauri.checkIn.askingToSayIt(sayItPrompts);
  await card.open({ fakeClock: true });
  await card.offer('construction');
  await expect(card.text(CUE)).toBeVisible();

  await card.later.click();
  await expect(card.text('Later — at your next break')).toBeVisible();
  await card.passTime(1_000);
  await card.undo.click();
  await expect(card.text(CUE)).toBeVisible();
  await card.passTime(5_000);
  expect(await tauri.calls('put_off_check_in')).toHaveLength(0);

  await card.later.click();
  await card.passTime(3_500);
  await expect.poll(async () => (await tauri.calls('put_off_check_in')).length).toBe(1);
  await expect.poll(async () => (await tauri.calls('dismiss_check_in_card')).length).toBe(1);
  expect(await tauri.calls('snooze_check_ins')).toHaveLength(0);
});

test('Busy sits behind the cross and quiets prompts for an hour', async ({ card, tauri }) => {
  tauri.checkIn.askingToSayIt(sayItPrompts);
  await card.open({ fakeClock: true });
  await card.offer('construction');
  await expect(card.text(CUE)).toBeVisible();
  await expect(card.busy).toBeHidden();

  await card.later.hover();
  await card.busy.click();
  await expect(card.text(/^Quiet for an hour, until \d\d:\d\d$/)).toBeVisible();
  await card.passTime(3_500);

  await expect.poll(async () => (await tauri.calls('snooze_check_ins')).length).toBe(1);
  await expect.poll(async () => (await tauri.calls('dismiss_check_in_card')).length).toBe(1);
  expect(await tauri.calls('put_off_check_in')).toHaveLength(0);
});

test('an untouched card drains its line, pauses on hover and counts as ignored at a minute', async ({
  card,
  page,
  tauri,
}) => {
  tauri.checkIn.askingToSayIt(sayItPrompts);
  await card.open({ fakeClock: true });
  await card.offer('construction');
  await expect(card.offerLine).toBeVisible();

  await page.mouse.move(180, 60);
  await card.passTime(70_000);
  expect(await tauri.calls('ignore_check_in')).toHaveLength(0);

  await page.mouse.move(600, 680);
  await card.passTime(30_000);
  expect(await tauri.calls('ignore_check_in')).toHaveLength(0);
  await card.passTime(31_000);

  await expect.poll(async () => (await tauri.calls('ignore_check_in')).length).toBe(1);
  await expect.poll(async () => (await tauri.calls('dismiss_check_in_card')).length).toBe(1);
});

test('a card the learner started never counts as ignored', async ({ card, tauri }) => {
  tauri.checkIn.askingToSayIt(sayItPrompts);
  await card.open({ fakeClock: true });
  await card.offer('construction');
  await expect(card.text(CUE)).toBeVisible();

  await card.typeInstead.click();
  await card.passTime(120_000);

  expect(await tauri.calls('ignore_check_in')).toHaveLength(0);
  await expect(card.offerLine).toHaveCount(0);
});
