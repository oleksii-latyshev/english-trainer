import { test as base, expect } from '@playwright/test';
import { App } from '../pages/app';
import { CheckInCardPage } from '../pages/check-in-card-page';
import { CheckInPanelPage } from '../pages/check-in-panel-page';
import { ConversationsPage } from '../pages/conversations-page';
import { FirstRunPage } from '../pages/first-run-page';
import { GrowthPage } from '../pages/growth-page';
import { LessonPage } from '../pages/lesson-page';
import { ListenPage } from '../pages/listen-page';
import { LockInPage } from '../pages/lock-in-page';
import { MemoryPage } from '../pages/memory-page';
import { MistakeRunPage } from '../pages/mistake-run-page';
import { MistakesPage } from '../pages/mistakes-page';
import { ProgressPage } from '../pages/progress-page';
import { RehearsePage } from '../pages/rehearse-page';
import { RetellPage } from '../pages/retell-page';
import { ReviewPage } from '../pages/review-page';
import { SayBetterPage } from '../pages/say-better-page';
import { SettingsPage } from '../pages/settings-page';
import { StartPage } from '../pages/start-page';
import { TalkPage } from '../pages/talk-page';
import { WordCapturePage } from '../pages/word-capture-page';
import { WrapupPage } from '../pages/wrapup-page';
import { WriteForWorkPage } from '../pages/write-for-work-page';
import { FakeBackend } from './tauri';

type Fixtures = {
  tauri: FakeBackend;
  app: App;
  start: StartPage;
  panel: CheckInPanelPage;
  card: CheckInCardPage;
  conversations: ConversationsPage;
  growth: GrowthPage;
  progress: ProgressPage;
  talk: TalkPage;
  wrapup: WrapupPage;
  memory: MemoryPage;
  mistakes: MistakesPage;
  mistakeRun: MistakeRunPage;
  lesson: LessonPage;
  listen: ListenPage;
  lockIn: LockInPage;
  retell: RetellPage;
  writeForWork: WriteForWorkPage;
  rehearse: RehearsePage;
  sayBetter: SayBetterPage;
  review: ReviewPage;
  settings: SettingsPage;
  firstRun: FirstRunPage;
  wordPanel: WordCapturePage;
};

export const test = base.extend<Fixtures>({
  tauri: async ({ page }, use, testInfo) => {
    const backend = new FakeBackend(page);
    await use(backend);
    if (testInfo.status !== 'passed' || backend.toleratesUnhandledCommands) return;
    await expect.poll(() => backend.unhandledCommandErrors()).toEqual([]);
  },
  app: async ({ page, tauri }, use) => {
    await use(new App(page, tauri));
  },
  start: async ({ page }, use) => {
    await use(new StartPage(page));
  },
  wordPanel: async ({ page, tauri }, use) => {
    await use(new WordCapturePage(page, tauri));
  },
  panel: async ({ page, tauri }, use) => {
    await use(new CheckInPanelPage(page, tauri));
  },
  card: async ({ page, tauri }, use) => {
    await use(new CheckInCardPage(page, tauri));
  },
  conversations: async ({ page }, use) => {
    await use(new ConversationsPage(page));
  },
  growth: async ({ page }, use) => {
    await use(new GrowthPage(page));
  },
  progress: async ({ page }, use) => {
    await use(new ProgressPage(page));
  },
  talk: async ({ page }, use) => {
    await use(new TalkPage(page));
  },
  wrapup: async ({ page }, use) => {
    await use(new WrapupPage(page));
  },
  memory: async ({ page }, use) => {
    await use(new MemoryPage(page));
  },
  mistakes: async ({ page }, use) => {
    await use(new MistakesPage(page));
  },
  mistakeRun: async ({ page }, use) => {
    await use(new MistakeRunPage(page));
  },
  lesson: async ({ page }, use) => {
    await use(new LessonPage(page));
  },
  listen: async ({ page }, use) => {
    await use(new ListenPage(page));
  },
  lockIn: async ({ page }, use) => {
    await use(new LockInPage(page));
  },
  rehearse: async ({ page }, use) => {
    await use(new RehearsePage(page));
  },
  retell: async ({ page }, use) => {
    await use(new RetellPage(page));
  },
  writeForWork: async ({ page }, use) => {
    await use(new WriteForWorkPage(page));
  },
  sayBetter: async ({ page }, use) => {
    await use(new SayBetterPage(page));
  },
  review: async ({ page }, use) => {
    await use(new ReviewPage(page));
  },
  settings: async ({ page }, use) => {
    await use(new SettingsPage(page));
  },
  firstRun: async ({ page }, use) => {
    await use(new FirstRunPage(page));
  },
});

export { expect };
