import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { useNavigate } from '@tanstack/react-router';
import { useContext } from 'react';
import {
  isSessionBusyAtom,
  isSessionOpenAtom,
  practiceErrorAtom,
  startOrResumePractice,
  startPracticeAtom,
} from '@/core/practice-session';
import { TalkIntro } from '@/features/lesson-of-the-day';
import {
  canStart,
  practiceSelectionAtom,
  selectionSummary,
  toPracticeOptions,
} from '@/features/practice-setup';

const PICK_A_TOPIC = 'Add a subject under Change on Start, then come back to the lesson.';

type Props = { isWarmupSkipped: boolean; isBusy: boolean };

export function TalkStep({ isWarmupSkipped, isBusy }: Props) {
  const registry = useContext(RegistryContext);
  const navigate = useNavigate();
  const selection = useAtomValue(practiceSelectionAtom);
  const practiceError = useAtomValue(practiceErrorAtom);
  const isStarting = useAtomValue(isSessionBusyAtom);
  const isSessionOpen = useAtomValue(isSessionOpenAtom);
  const isStartable = canStart(selection);

  function talk() {
    if (isSessionOpen) {
      startOrResumePractice(registry, () => void navigate({ to: '/conversation' }));
      return;
    }
    registry.set(startPracticeAtom, toPracticeOptions(selection));
  }

  return (
    <TalkIntro
      error={practiceError || (isStartable ? '' : PICK_A_TOPIC)}
      hasOpenConversation={isSessionOpen}
      isDisabled={isBusy || isStarting || (!isSessionOpen && !isStartable)}
      isWarmupSkipped={isWarmupSkipped}
      onTalk={talk}
      summary={selectionSummary(selection)}
    />
  );
}
