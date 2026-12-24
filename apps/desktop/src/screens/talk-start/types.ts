import type { InterviewKind } from '@/features/mock-interview';
import type { PracticeOptions, StartStatus } from '@/features/practice-setup';
import type { WarmupPhrase } from '@/features/review-warmup';
import type { RolePlayKind } from '@/features/role-play';
import type { OpenSession } from '@/features/session-resume';

export type ReviewSummary = {
  readonly dueCount: number;
  readonly nextPhrase: WarmupPhrase | undefined;
};

export type TalkStartScreenProps = {
  readonly learnerName: string;
  readonly status: StartStatus;
  readonly error: string;
  readonly openSession: OpenSession | undefined;
  readonly review: ReviewSummary | undefined;
  readonly onStart: (options: PracticeOptions) => void;
  readonly onStartInterview: (kind: InterviewKind) => void;
  readonly onStartRolePlay: (kind: RolePlayKind) => void;
  readonly onStartWarmup: (options: PracticeOptions) => void;
  readonly onContinue: () => void;
  readonly onOpenLesson: () => void;
  readonly onOpenLockIn: (sessionId: number) => void;
  readonly onOpenRetell: () => void;
  readonly onOpenWriteForWork: () => void;
  readonly onOpenRehearse: () => void;
  readonly onOpenConversation: (sessionId: number) => void;
  readonly onSeeAllConversations: () => void;
};
