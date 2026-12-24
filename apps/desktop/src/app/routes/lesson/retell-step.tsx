import { useAtomValue } from '@effect/atom-react';
import { useNavigate } from '@tanstack/react-router';
import { isSessionBusyAtom, isSessionOpenAtom } from '@/core/practice-session';
import { type LessonView, retellHandoff } from '@/features/lesson-of-the-day';
import { RetellDrill, type RetellFinished } from '@/features/retell-drill';
import { micBlockedReason } from '../mistakes/mic-blocked-reason';

type Props = {
  view: LessonView;
  onFinished: (finished: RetellFinished) => void;
  onNext: () => void;
};

export function RetellStep({ view, onFinished, onNext }: Props) {
  const navigate = useNavigate();
  const isBusy = useAtomValue(isSessionBusyAtom);
  const isSessionOpen = useAtomValue(isSessionOpenAtom);
  return (
    <div className="w-full">
      <RetellDrill
        lesson={retellHandoff(view)}
        micBlockedReason={micBlockedReason({ isSessionOpen, isAudioBusy: isBusy })}
        onFinished={onFinished}
        onLeave={onNext}
        onOpenDebrief={(sessionId) =>
          void navigate({
            to: '/conversations/$sessionId',
            params: { sessionId: String(sessionId) },
          })
        }
      />
    </div>
  );
}
