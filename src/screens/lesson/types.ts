import type { ReactNode } from 'react';
import type { LessonView } from '@/features/lesson-of-the-day';

export type LessonScreenProps = {
  readonly view: LessonView;
  readonly isBusy: boolean;
  readonly onSkip: () => void;
  readonly onFinishLater: () => void;
  readonly children: ReactNode;
};
