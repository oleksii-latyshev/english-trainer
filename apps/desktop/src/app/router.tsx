import {
  createMemoryHistory,
  createRootRoute,
  createRoute,
  createRouter,
} from '@tanstack/react-router';
import { ConversationRoute, ConversationsRoute } from '@/app/routes/conversations';
import { FirstRunRoute } from '@/app/routes/first-run';
import { GrowthRoute } from '@/app/routes/growth';
import { LessonRoute } from '@/app/routes/lesson';
import { LockInRoute } from '@/app/routes/lock-in';
import { MemoryRoute } from '@/app/routes/memory';
import { MemoryReviewRoute } from '@/app/routes/memory/review';
import {
  MistakeCardRoute,
  MistakeRunRoute,
  MistakesRoute,
  SayBetterRoute,
} from '@/app/routes/mistakes';
import { ProgressRoute } from '@/app/routes/progress';
import { RehearseRoute } from '@/app/routes/rehearse';
import { RetellRoute } from '@/app/routes/retell';
import { SettingsEvaRoute, SettingsRoute } from '@/app/routes/settings';
import { TalkRoute } from '@/app/routes/talk';
import { TalkStartRoute } from '@/app/routes/talk-start';
import { WrapUpRoute } from '@/app/routes/wrap-up';
import { WriteForWorkRoute } from '@/app/routes/write-for-work';
import { FIRST_RUN_PATH } from '@/core/first-run';
import { GROWTH_PATH } from '@/screens/growth';
import { LESSON_PATH } from '@/screens/lesson';
import { PROGRESS_PATH } from '@/screens/progress';
import { REHEARSE_PATH } from '@/screens/rehearse';
import { RETELL_PATH } from '@/screens/retell';
import { WRITE_FOR_WORK_PATH } from '@/screens/write-for-work';
import { AppShell } from './shell/app-shell';

const rootRoute = createRootRoute({
  component: AppShell,
});

const indexRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/',
  component: TalkStartRoute,
});

const conversationRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/conversation',
  component: TalkRoute,
});

const mistakesRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/mistakes',
  component: MistakesRoute,
});

const mistakeCardRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/mistakes/$mistakeId',
  component: MistakeCardRoute,
});

const mistakeRunRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/mistakes/practice/$runId',
  component: MistakeRunRoute,
});

const lockInRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/lock-in/$sessionId',
  component: LockInRoute,
});

const rehearseRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: REHEARSE_PATH,
  component: RehearseRoute,
});

const rehearseSessionRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: `${REHEARSE_PATH}/$sessionId`,
  component: RehearseRoute,
});

const sayBetterRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/mistakes/say-better',
  component: SayBetterRoute,
});

const memoryRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/memory',
  component: MemoryRoute,
});

const memoryReviewRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/memory/review',
  component: MemoryReviewRoute,
});

const settingsRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/settings',
  component: SettingsRoute,
});

const settingsEvaRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/settings/eva',
  component: SettingsEvaRoute,
});

const growthRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: GROWTH_PATH,
  component: GrowthRoute,
});

const progressRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PROGRESS_PATH,
  component: ProgressRoute,
});

const retellRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: RETELL_PATH,
  component: RetellRoute,
});

const lessonRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: LESSON_PATH,
  component: LessonRoute,
});

const writeForWorkRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: WRITE_FOR_WORK_PATH,
  component: WriteForWorkRoute,
});

const firstRunRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: FIRST_RUN_PATH,
  component: FirstRunRoute,
});

const summaryRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/summary',
  component: WrapUpRoute,
});

const conversationsRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/conversations',
  component: ConversationsRoute,
});

const reopenedConversationRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/conversations/$sessionId',
  component: ConversationRoute,
});

const routeTree = rootRoute.addChildren([
  indexRoute,
  conversationRoute,
  mistakesRoute,
  mistakeCardRoute,
  mistakeRunRoute,
  lockInRoute,
  rehearseRoute,
  rehearseSessionRoute,
  sayBetterRoute,
  memoryRoute,
  memoryReviewRoute,
  settingsRoute,
  settingsEvaRoute,
  growthRoute,
  progressRoute,
  retellRoute,
  lessonRoute,
  writeForWorkRoute,
  firstRunRoute,
  summaryRoute,
  conversationsRoute,
  reopenedConversationRoute,
]);

const memoryHistory = createMemoryHistory({
  initialEntries: ['/'],
});

export const router = createRouter({
  routeTree,
  history: memoryHistory,
});

void router.load();

type AppRouter = typeof router;

declare module '@tanstack/react-router' {
  // biome-ignore lint/style/useConsistentTypeDefinitions: module augmentation merges only interfaces
  interface Register {
    router: AppRouter;
  }
}
