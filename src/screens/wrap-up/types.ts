import type { RuleKey } from '@/core/mistakes';

export type WrapUpScreenProps = {
  readonly sessionId?: number;
  readonly isStartingRun: boolean;
  readonly onLeave: () => void;
  readonly onPractiseRule: (ruleKey: RuleKey) => void;
  readonly onLockIn: (sessionId: number) => void;
  readonly onRehearse: (sessionId: number) => void;
};

export type LessonDebriefScreenProps = {
  readonly sessionId: number;
  readonly isStartingRun: boolean;
  readonly onNext: () => void;
  readonly onPractiseRule: (ruleKey: RuleKey) => void;
  readonly onRehearse: (sessionId: number) => void;
};
