import type { CaptureView } from '@/core/answer-capture';
import type {
  AnswerShapeSchema,
  AttemptComparisonSchema,
  ConnectorCardSchema,
  CrutchCardSchema,
  IpcDecodeError,
  IpcError,
  PracticeDialogueSchema,
  TurnCoachingSchema,
  TurnFeedbackSchema,
} from '@/core/ipc';
import type { LockInOffer as MistakesLockInOffer } from '@/core/mistakes';

export type TurnCoaching = typeof TurnCoachingSchema.Type;

export type CoachingFailure = Extract<TurnCoaching, { state: 'failed' }>['reason'];

export type TurnFeedback = typeof TurnFeedbackSchema.Type;

export type DebriefWord = ReviewedConversation['debrief_words'][number];

export type DebriefWin = ReviewedConversation['debrief_wins'][number];

export type FocusRule = NonNullable<ReviewedConversation['focus_rule']>;

export type RuleKey = FocusRule['rule_key'];

export type RolePlayDebrief = NonNullable<ReviewedConversation['role_play']>;

export type GoalStatus = RolePlayDebrief['status'];

export type Habit = ReviewedConversation['habits'][number];

export type CrutchCard = typeof CrutchCardSchema.Type;

export type ConnectorCard = typeof ConnectorCardSchema.Type;

export type AnswerShape = typeof AnswerShapeSchema.Type;

export type AttemptComparison = typeof AttemptComparisonSchema.Type;

export type ReviewedConversation = typeof PracticeDialogueSchema.Type;

export type CoachingNoteFailure = IpcError | IpcDecodeError;

export type AnswerTarget = {
  readonly sessionId: number;
  readonly sequence: number;
};

export type SayAgainView =
  | { readonly tag: 'idle' }
  | { readonly tag: 'busy' }
  | { readonly tag: 'requesting' }
  | { readonly tag: 'capturing' }
  | { readonly tag: 'transcribing' }
  | { readonly tag: 'comparing' }
  | {
      readonly tag: 'failed';
      readonly message: string;
      readonly canRetryTranscription: boolean;
    };

export type LockInOffer = MistakesLockInOffer;

export type SelfFixSpeechView = CaptureView | { readonly tag: 'busy' };
