import { debriefConversation, forTwoYears } from '../data/debrief';
import { lockInItems } from '../data/lock-in';
import { wrapupSummary } from '../data/wrapup';
import { expect } from '../fixtures';
import type { FakeBackend } from '../fixtures/tauri';
import type { App } from '../pages/app';
import type { LockInPage } from '../pages/lock-in-page';
import type { StartPage } from '../pages/start-page';
import type { TalkPage } from '../pages/talk-page';
import type { WrapupPage } from '../pages/wrapup-page';

const FOCUS_RULE = {
  rule_key: 'subject_verb_agreement',
  title: 'Subject-verb agreement',
  summary: 'The verb agrees with its subject in number and person.',
  in_session: 2,
  open: 2,
  came_back: false,
} as const;

const GAP_WORDS: Record<number, string> = { 11: 'goes', 12: 'does', 13: 'at' };

type Screens = {
  app: App;
  start: StartPage;
  talk: TalkPage;
  wrapup: WrapupPage;
  tauri: FakeBackend;
};

export async function openSummary({ app, start, talk, wrapup, tauri }: Screens) {
  const { session, dialogue } = debriefConversation(undefined, [], [], FOCUS_RULE);
  tauri.coaching.available();
  tauri.speech.grantMicrophone();
  tauri.lockIn.offering();
  tauri.session.withOpenSession(session, dialogue);
  tauri.wrapup.finishingWith(wrapupSummary());
  await app.open();
  await start.continueSession();
  await talk.finish();
  await expect(wrapup.review(1)).toBeVisible();
  await wrapup.take(forTwoYears.phrase).click();
  await wrapup.next();
  await wrapup.next();
  await wrapup.next();
  await expect(wrapup.summary).toBeVisible();
}

export async function skipFixRound(lockIn: LockInPage) {
  for (const _item of lockInItems) await lockIn.skipFix();
}

export async function roundOneAllRight(lockIn: LockInPage) {
  for (const item of lockInItems) {
    await lockIn.choose(item.corrected);
    await expect(lockIn.right).toBeVisible();
    await lockIn.next.click();
  }
}

export async function playRound(lockIn: LockInPage, round: number) {
  for (const item of lockInItems) {
    if (round === 1) await lockIn.choose(item.corrected);
    if (round === 2) await lockIn.fillGap(GAP_WORDS[item.mistake_id]);
    if (round === 3) await lockIn.write(item.corrected);
    if (round === 4) await lockIn.sayIt();
    await expect(lockIn.right).toBeVisible();
    await lockIn.next.click();
  }
}
