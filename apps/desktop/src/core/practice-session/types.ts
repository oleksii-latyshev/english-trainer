import type {
  AttemptComparisonSchema,
  ConversationTurn,
  FinishedSessionSchema,
  IpcDecodeError,
  IpcError,
  PracticeModeSchema,
  PracticePhaseSchema,
  PracticeSessionSchema,
} from '@/core/ipc';

export type PracticeMode = typeof PracticeModeSchema.Type;

export type PracticePhase = typeof PracticePhaseSchema.Type;

export type AttemptComparison = typeof AttemptComparisonSchema.Type;

export type PracticeSession = typeof PracticeSessionSchema.Type;

export type FinishedSession = typeof FinishedSessionSchema.Type;

export type TalkPhrase = PracticeSession['phrases'][number];

export type AcceptedTurn = Pick<
  ConversationTurn,
  'question' | 'spoken_reply' | 'interview' | 'phrases' | 'phrase_hint' | 'corrected_words'
>;

export type PracticeFailure = IpcError | IpcDecodeError;

type DurationGoalSeconds = 120 | 300 | 600 | 900 | null;

export type StartOptions = {
  readonly topic_id: string;
  readonly topic_custom: string | null;
  readonly duration_goal_seconds: DurationGoalSeconds;
  readonly practice_mode?: PracticeMode;
  readonly mock_interview?: boolean;
  readonly steer_to_rule?: boolean;
  readonly phrases_of_the_day?: boolean;
};

export type SessionDetails = {
  readonly sessionId: number;
  readonly question: string;
  readonly turnCount: number;
  readonly targetTurns: number;
  readonly retryEvidence: readonly AttemptComparison[];
  readonly topicId: string;
  readonly topicLabel: string;
  readonly topicCustom: string | null;
  readonly durationGoalSeconds: number | null;
  readonly activeDurationMs: number;
  readonly startedAt: number;
  readonly isClockRunning: boolean;
  readonly clockSnapshotAtMs: number;
  readonly practiceMode: PracticeMode;
  readonly practicePhase: PracticePhase;
  readonly writtenTurnCount: number;
  readonly spokenTurnCount: number;
  readonly isMistakePractice: boolean;
  readonly interview: InterviewState | null;
  readonly rolePlay: RolePlayBrief | null;
  readonly phrases: readonly TalkPhrase[];
  readonly phraseHint: string | null;
  readonly correctedWords: string | null;
};

export type RolePlayBrief = NonNullable<PracticeSession['role_play']>;

export type InterviewState = {
  readonly questionNumber: number;
  readonly questionTotal: number;
  readonly isFinished: boolean;
};

export type PracticeState =
  | { readonly tag: 'idle' }
  | { readonly tag: 'loading' }
  | { readonly tag: 'starting' }
  | { readonly tag: 'completed'; readonly summary: FinishedSession }
  | ({ readonly tag: 'active' | 'waiting' | 'finishing' } & SessionDetails);
