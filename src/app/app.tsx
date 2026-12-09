import { RegistryContext, useAtomMount, useAtomValue } from '@effect/atom-react';
import { RouterProvider } from '@tanstack/react-router';
import type { AtomRegistry } from 'effect/reactivity';
import { useContext, useEffect, useRef } from 'react';
import { useFirstRunGate } from '@/app/routes/first-run/use-first-run-gate';
import { openRequestAtom, openRequestsListenerAtom } from '@/core/check-in';
import type { FinishedPracticeSession } from '@/core/ipc';
import {
  dismissSummary,
  isRestoringAtom,
  isSessionOpenAtom,
  practiceStateAtom,
  restorePracticeAtom,
} from '@/core/practice-session';
import { practiceTurnEffectsAtom } from '@/core/practice-turn';
import { completeWaitingTalk, lessonAtom } from '@/features/lesson-of-the-day';
import { LESSON_PATH } from '@/screens/lesson';
import { ToastProvider } from '@/shared/ui/toast';
import { router } from './router';
import './styles.css';

function summaryPath(
  registry: AtomRegistry.AtomRegistry,
  summary: Pick<FinishedPracticeSession, 'session_id' | 'turn_count'>,
) {
  const isLessonTalk = summary.turn_count > 0 && completeWaitingTalk(registry, summary.session_id);
  if (!isLessonTalk) return '/summary';
  dismissSummary(registry);
  return LESSON_PATH;
}

function useSessionNavigation() {
  const registry = useContext(RegistryContext);
  const state = useAtomValue(practiceStateAtom);
  const previousTag = useRef(state.tag);
  const completedSessionId = useRef<unknown>(null);

  useEffect(() => {
    const previous = previousTag.current;
    previousTag.current = state.tag;
    if (previous === 'starting' && state.tag === 'active') {
      void router.navigate({ to: '/conversation' });
    }
    if (state.tag === 'completed' && completedSessionId.current !== state.summary.session_id) {
      completedSessionId.current = state.summary.session_id;
      void router.navigate({ to: summaryPath(registry, state.summary) });
    }
  }, [state, registry]);
}

function useOpenInApp() {
  useAtomMount(openRequestsListenerAtom);
  const request = useAtomValue(openRequestAtom);
  useEffect(() => {
    if (request !== null) router.history.push(request.path);
  }, [request]);
}

export function App() {
  useAtomMount(restorePracticeAtom);
  useAtomMount(practiceTurnEffectsAtom);
  useAtomMount(lessonAtom);
  useFirstRunGate({
    isRestoring: useAtomValue(isRestoringAtom),
    hasSession: useAtomValue(isSessionOpenAtom),
  });
  useSessionNavigation();
  useOpenInApp();

  return (
    <>
      <RouterProvider router={router} />
      <ToastProvider />
    </>
  );
}
