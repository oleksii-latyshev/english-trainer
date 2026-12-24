import { RegistryContext, useAtomMount, useAtomValue } from '@effect/atom-react';
import { Outlet, useNavigate, useRouterState } from '@tanstack/react-router';
import { AsyncResult } from 'effect/reactivity';
import { useContext } from 'react';
import { canChangeSessionAtom } from '@/core/answer-capture';
import { microphoneSnapshotAtom } from '@/core/audio';
import { FIRST_RUN_PATH } from '@/core/first-run';
import { dueMemory, learningMemoryAtom } from '@/core/learning-memory';
import { dueMistakeCountAtom, mistakesUpdatesAtom } from '@/core/mistakes';
import {
  isSessionBusyAtom,
  isSessionOpenAtom,
  isTeacherCall,
  practiceStateAtom,
  sessionDetailsAtom,
  startOrResumePractice,
} from '@/core/practice-session';
import { dueSayBetterCountAtom } from '@/core/say-better';
import {
  isTranslatablePath,
  LOOKUP_ROOT_ATTRIBUTE,
  TranslationLayer,
} from '@/features/text-translation';
import { GROWTH_PATH } from '@/screens/growth';
import { LESSON_PATH } from '@/screens/lesson';
import { PROGRESS_PATH } from '@/screens/progress';
import { REHEARSE_PATH } from '@/screens/rehearse';
import {
  activeSettingsSection,
  EVA_SETTINGS_PATH,
  type SettingsSectionId,
} from '@/screens/settings';
import type { DueCounts, NavEntry } from './navigation';
import { Sidebar } from './sidebar';

const LOOKUP_ROOT = { [LOOKUP_ROOT_ATTRIBUTE]: '' };

function useNavigationLocked(): boolean {
  const canChangeSession = useAtomValue(canChangeSessionAtom);
  const practiceTag = useAtomValue(practiceStateAtom).tag;
  const isBusy = useAtomValue(isSessionBusyAtom);
  return !canChangeSession || practiceTag === 'waiting' || isBusy;
}

function useIsInCall(currentPath: string): boolean {
  const session = useAtomValue(sessionDetailsAtom);
  return currentPath === '/conversation' && session !== undefined && isTeacherCall(session);
}

function useDueCounts(): DueCounts {
  const due = dueMemory(useAtomValue(learningMemoryAtom));
  const mistakes = useAtomValue(dueMistakeCountAtom) + useAtomValue(dueSayBetterCountAtom);
  return { memory: due.tag === 'ready' ? due.dueCount : 0, mistakes };
}

function useShellNavigation(navigationLocked: boolean) {
  const registry = useContext(RegistryContext);
  const isSessionOpen = useAtomValue(isSessionOpenAtom);
  const navigate = useNavigate();

  function handleNavigate(item: NavEntry) {
    if (navigationLocked) return;
    if (item.path === '/' && isSessionOpen) {
      startOrResumePractice(registry, () => void navigate({ to: '/conversation' }));
      return;
    }
    void navigate({ to: item.path });
  }

  function handleOpenGrowth() {
    if (navigationLocked) return;
    void navigate({ to: GROWTH_PATH });
  }

  function handleOpenProgress() {
    if (navigationLocked) return;
    void navigate({ to: PROGRESS_PATH });
  }

  function handleSettingsSection(id: SettingsSectionId) {
    if (navigationLocked) return;
    if (id === 'eva') {
      void navigate({ to: EVA_SETTINGS_PATH });
      return;
    }
    void navigate({ to: '/settings', hash: id });
  }

  return { handleNavigate, handleOpenGrowth, handleOpenProgress, handleSettingsSection };
}

export function AppShell() {
  useAtomMount(mistakesUpdatesAtom);
  const dueCounts = useDueCounts();
  const microphone = AsyncResult.getOrElse(useAtomValue(microphoneSnapshotAtom), () => ({
    status: 'off' as const,
  }));
  const navigationLocked = useNavigationLocked();
  const currentPath = useRouterState({ select: (state) => state.location.pathname });
  const currentHash = useRouterState({ select: (state) => state.location.hash });
  const { handleNavigate, handleOpenGrowth, handleOpenProgress, handleSettingsSection } =
    useShellNavigation(navigationLocked);
  const isInCall = useIsInCall(currentPath);
  const isFocusedPage =
    isInCall ||
    currentPath === '/summary' ||
    currentPath.startsWith('/conversations/') ||
    currentPath.startsWith('/lock-in/') ||
    currentPath === LESSON_PATH ||
    currentPath === REHEARSE_PATH ||
    currentPath.startsWith(`${REHEARSE_PATH}/`) ||
    currentPath === FIRST_RUN_PATH;

  return (
    <div className="text-foreground flex h-dvh gap-3 overflow-hidden p-3">
      {!isFocusedPage && (
        <Sidebar
          activeSection={activeSettingsSection(currentPath, currentHash)}
          currentPath={currentPath}
          dueCounts={dueCounts}
          microphoneStatus={microphone.status}
          navigationLocked={navigationLocked}
          onNavigate={handleNavigate}
          onOpenGrowth={handleOpenGrowth}
          onOpenProgress={handleOpenProgress}
          onSettingsSection={handleSettingsSection}
        />
      )}
      <main
        className="fills-screen:flex fills-screen:flex-col fills-screen:overflow-hidden fills-screen:p-0 max-rail:px-4 max-rail:pt-6 max-rail:pb-12 min-h-0 min-w-0 flex-1 overflow-y-auto overscroll-contain px-5 pt-8 pb-16 sm:px-8 xl:px-12"
        {...LOOKUP_ROOT}
      >
        <Outlet />
      </main>
      {isTranslatablePath(currentPath) && (
        <TranslationLayer hasLauncher={!isInCall} key={currentPath} />
      )}
    </div>
  );
}
