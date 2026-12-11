import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { useNavigate } from '@tanstack/react-router';
import { AsyncResult } from 'effect/reactivity';
import { useContext } from 'react';
import { todayPhrasesAtom } from '@/core/phrase-drill';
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

type Props = { isFixSkipped: boolean; isBusy: boolean };

export function TalkStep({ isFixSkipped, isBusy }: Props) {
  const registry = useContext(RegistryContext);
  const navigate = useNavigate();
  const selection = useAtomValue(practiceSelectionAtom);
  const practiceError = useAtomValue(practiceErrorAtom);
  const isStarting = useAtomValue(isSessionBusyAtom);
  const isSessionOpen = useAtomValue(isSessionOpenAtom);
  const phrases = AsyncResult.getOrElse(useAtomValue(todayPhrasesAtom), () => []);
  const isStartable = canStart(selection);

  function talk() {
    if (isSessionOpen) {
      startOrResumePractice(registry, () => void navigate({ to: '/conversation' }));
      return;
    }
    registry.set(startPracticeAtom, {
      ...toPracticeOptions(selection),
      phrases_of_the_day: phrases.length > 0,
    });
  }

  return (
    <TalkIntro
      error={practiceError || (isStartable ? '' : PICK_A_TOPIC)}
      hasOpenConversation={isSessionOpen}
      isDisabled={isBusy || isStarting || (!isSessionOpen && !isStartable)}
      isFixSkipped={isFixSkipped}
      onTalk={talk}
      phrases={phrases}
      summary={selectionSummary(selection)}
    />
  );
}
