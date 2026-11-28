import { debriefConversation } from '../data/debrief';
import { retellPrompt, retellTranscripts } from '../data/retell';
import { wrapupSummary } from '../data/wrapup';
import { expect, test } from '../fixtures';
import type { FakeBackend } from '../fixtures/tauri';
import type { App } from '../pages/app';
import type { RetellPage } from '../pages/retell-page';
import type { StartPage } from '../pages/start-page';

const ROUND_MS = [240_000, 180_000, 120_000];
const COUNTDOWN_START = ['4:00', '3:00', '2:00'];
const SPEECH_DETECTION_BUFFER_MS = 600;

type Scene = { app: App; start: StartPage; retell: RetellPage; tauri: FakeBackend };

async function beginRetelling({ app, start, retell, tauri }: Scene) {
  tauri.speech.grantMicrophone();
  tauri.retell.withTranscripts(retellTranscripts);
  await app.open();
  await expect(start.heading).toBeVisible();
  await retell.openFromStart.click();
  await expect(retell.heading).toBeVisible();
  await expect(retell.page.getByText(retellPrompt)).toBeVisible();
  await expect(retell.page.getByText('From your profile')).toBeVisible();
  await retell.anotherPrompt.click();
  await expect
    .poll(async () => (await tauri.calls('get_retell_prompt')).map((call) => call.args.offset))
    .toEqual([0, 1]);
  await retell.beginRound.click();
}

async function tellRound({ app, retell }: Scene, index: number) {
  await expect(retell.roundHeading(index + 1)).toBeVisible();
  await expect(retell.timer).toHaveText(COUNTDOWN_START[index]);
  await retell.page.waitForTimeout(SPEECH_DETECTION_BUFFER_MS);
  await app.advanceClock(ROUND_MS[index]);
}

test('three rounds count down 4:00, 3:00 and 2:00 and end in a result card', async ({
  app,
  start,
  retell,
  tauri,
}) => {
  await app.useFakeClock();
  const scene = { app, start, retell, tauri };
  await beginRetelling(scene);
  for (const index of [0, 1, 2]) await tellRound(scene, index);

  await expect(retell.result).toBeVisible();
  await expect(retell.result).toContainText('Faster each time: 92 → 108 → 121 wpm');
  await expect(retell.result).toContainText('Smoother each time');
  await expect(retell.result).toContainText('Cleaner each time');
  await expect(retell.result).toContainText('Most of your first telling came with you');

  const [finish] = await tauri.calls('finish_retelling');
  const rounds = (finish.args.rounds ?? []) as { transcript: string; duration_ms: number }[];
  expect(finish.args.prompt).toBe(retellPrompt);
  expect(rounds.map((round) => round.transcript)).toEqual([...retellTranscripts]);
  expect(rounds.map((round) => round.duration_ms)).toEqual(ROUND_MS);
  expect(await tauri.calls('send_practice_turn')).toHaveLength(0);
});

test('Review round 3 sends only the last round to coaching and opens its Debrief', async ({
  app,
  start,
  retell,
  wrapup,
  tauri,
}) => {
  const { dialogue } = debriefConversation();
  tauri.coaching.available();
  tauri.history.with([], { ...wrapupSummary(), turn_count: 1 }, dialogue);
  await app.useFakeClock();
  const scene = { app, start, retell, tauri };
  await beginRetelling(scene);
  for (const index of [0, 1, 2]) await tellRound(scene, index);

  await retell.reviewRound.click();

  await expect(wrapup.reopenedHeading).toBeVisible();
  expect(await tauri.calls('review_retell_round')).toEqual([
    expect.objectContaining({ args: { sessionId: 41 } }),
  ]);
});
