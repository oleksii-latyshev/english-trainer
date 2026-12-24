import type {
  DebriefSelfFixSchema,
  ExerciseViewSchema,
  FixYesterdayViewSchema,
  InputKindSchema,
  IpcDecodeError,
  IpcError,
  LockInAnsweredSchema,
  LockInOfferSchema,
  LockInViewSchema,
  MistakeDetailSchema,
  MistakeGroupsSchema,
  RuleCardViewSchema,
  RunViewSchema,
} from '@/core/ipc';

export type MistakesFailure = IpcError | IpcDecodeError;

export type MistakeGroups = typeof MistakeGroupsSchema.Type;

export type MistakeGroup = MistakeGroups['groups'][number];

export type MistakeSummary = MistakeGroup['mistakes'][number];

export type MistakeDetail = typeof MistakeDetailSchema.Type;

export type RuleCard = typeof RuleCardViewSchema.Type;

export type RuleKey = RuleCard['rule_key'];

export type RunView = typeof RunViewSchema.Type;

export type ExerciseView = typeof ExerciseViewSchema.Type;

export type ExerciseResult = NonNullable<ExerciseView['result']>;

export type LockInOffer = typeof LockInOfferSchema.Type;

export type LockInView = typeof LockInViewSchema.Type;

export type LockInCard = NonNullable<LockInView['card']>;

export type LockInSummaryItem = NonNullable<LockInView['summary']>[number];

export type LockInAnswered = typeof LockInAnsweredSchema.Type;

export type LockInResult = LockInAnswered['result'];

export type InputKind = typeof InputKindSchema.Type;

export type RunTarget =
  | { readonly kind: 'due' }
  | { readonly kind: 'one'; readonly id: number }
  | { readonly kind: 'rule'; readonly ruleKey: RuleKey };

export type DebriefSelfFix = typeof DebriefSelfFixSchema.Type;

export type SelfFixPrompt = DebriefSelfFix['prompt'];

export type SelfFixResult = NonNullable<DebriefSelfFix['result']>;

export type FixYesterdayView = typeof FixYesterdayViewSchema.Type;

export type FixYesterdayCard = FixYesterdayView['cards'][number];
