import { Schema } from 'effect';
import type { AttemptOutcome } from '../bindings/AttemptOutcome';
import type { ContrastLine } from '../bindings/ContrastLine';
import type { ExerciseResult } from '../bindings/ExerciseResult';
import type { ExerciseView } from '../bindings/ExerciseView';
import type { GapSentenceView } from '../bindings/GapSentenceView';
import type { GapView } from '../bindings/GapView';
import type { InputKind } from '../bindings/InputKind';
import type { LessonState } from '../bindings/LessonState';
import type { LessonView } from '../bindings/LessonView';
import type { LessonWord } from '../bindings/LessonWord';
import type { LockInAnswered } from '../bindings/LockInAnswered';
import type { LockInCardView } from '../bindings/LockInCardView';
import type { LockInOffer } from '../bindings/LockInOffer';
import type { LockInPhase } from '../bindings/LockInPhase';
import type { LockInPreview } from '../bindings/LockInPreview';
import type { LockInResult } from '../bindings/LockInResult';
import type { LockInSheet } from '../bindings/LockInSheet';
import type { LockInSheetLine } from '../bindings/LockInSheetLine';
import type { LockInSummaryItem } from '../bindings/LockInSummaryItem';
import type { LockInView } from '../bindings/LockInView';
import type { MistakeDetail } from '../bindings/MistakeDetail';
import type { MistakeGroup } from '../bindings/MistakeGroup';
import type { MistakeGroups } from '../bindings/MistakeGroups';
import type { MistakeRule } from '../bindings/MistakeRule';
import type { MistakeSummary } from '../bindings/MistakeSummary';
import type { MistakesUpdated } from '../bindings/MistakesUpdated';
import type { RuleCardView } from '../bindings/RuleCardView';
import type { RuleKey } from '../bindings/RuleKey';
import type { RunKind } from '../bindings/RunKind';
import type { RunView } from '../bindings/RunView';
import { bindingSchema } from './binding-schema';

const Count = Schema.Int.check(Schema.isGreaterThanOrEqualTo(0));

export const MISTAKES_UPDATED_EVENT = 'mistakes-updated';

export const RuleKeySchema = bindingSchema<RuleKey>()(
  Schema.Literals([
    'past_simple_vs_present_perfect',
    'past_perfect',
    'present_simple_vs_continuous',
    'future_forms',
    'conditionals',
    'subject_verb_agreement',
    'articles',
    'prepositions',
    'question_word_order',
    'embedded_question_order',
    'word_order',
    'plural_and_countable',
    'comparatives',
    'gerund_vs_infinitive',
    'modal_verbs',
    'word_choice',
    'collocation',
    'other',
  ]),
);

const LessonStateSchema = bindingSchema<LessonState>()(
  Schema.Literals(['pending', 'ready', 'failed']),
);

const ContrastLineSchema = bindingSchema<ContrastLine>()(
  Schema.Struct({ label: Schema.String, sentence: Schema.String }),
);

const LessonWordSchema = bindingSchema<LessonWord>()(
  Schema.Struct({ word: Schema.String, meaning: Schema.String }),
);

const LessonViewSchema = bindingSchema<LessonView>()(
  Schema.Struct({
    explanation: Schema.String,
    contrast: Schema.Array(ContrastLineSchema),
    examples: Schema.Array(Schema.String),
    word: Schema.NullOr(LessonWordSchema),
  }),
);

const MistakeRuleSchema = bindingSchema<MistakeRule>()(
  Schema.Struct({ rule_key: RuleKeySchema, title: Schema.String }),
);

const MistakeSummarySchema = bindingSchema<MistakeSummary>()(
  Schema.Struct({
    id: Schema.Int,
    said: Schema.String,
    corrected: Schema.String,
    rule_key: Schema.NullOr(RuleKeySchema),
    lesson_state: LessonStateSchema,
    ladder_step: Count,
    is_fixed: Schema.Boolean,
    is_due: Schema.Boolean,
    last_seen_at: Schema.Int,
  }),
);

const MistakeGroupSchema = bindingSchema<MistakeGroup>()(
  Schema.Struct({
    rule_key: RuleKeySchema,
    title: Schema.String,
    summary: Schema.String,
    mistake_count: Count,
    fixed_count: Count,
    due_count: Count,
    relapse_count: Count,
    last_relapse_at: Schema.NullOr(Schema.Int),
    mistakes: Schema.Array(MistakeSummarySchema),
  }),
);

export const MistakeGroupsSchema = bindingSchema<MistakeGroups>()(
  Schema.Struct({
    groups: Schema.Array(MistakeGroupSchema),
    ungrouped: Schema.Array(MistakeSummarySchema),
    due_count: Count,
  }),
);

export const MistakeDetailSchema = bindingSchema<MistakeDetail>()(
  Schema.Struct({
    id: Schema.Int,
    question: Schema.String,
    said: Schema.String,
    corrected: Schema.String,
    review_explanation: Schema.String,
    session_id: Schema.NullOr(Schema.Int),
    sequence: Schema.NullOr(Schema.Int),
    last_seen_at: Schema.Int,
    ladder_step: Count,
    fixed_at: Schema.NullOr(Schema.Int),
    next_review_at: Schema.Int,
    is_due: Schema.Boolean,
    rule: Schema.NullOr(MistakeRuleSchema),
    lesson_state: LessonStateSchema,
    lesson: Schema.NullOr(LessonViewSchema),
  }),
);

export const RuleCardViewSchema = bindingSchema<RuleCardView>()(
  Schema.Struct({
    rule_key: RuleKeySchema,
    title: Schema.String,
    summary: Schema.String,
    body: Schema.NullOr(Schema.String),
    examples: Schema.Array(Schema.String),
  }),
);

export const MistakesUpdatedSchema = bindingSchema<MistakesUpdated>()(
  Schema.Struct({ lessons_ready: Count }),
);

const AttemptOutcomeSchema = bindingSchema<AttemptOutcome>()(
  Schema.Literals(['pass', 'miss', 'checking', 'retry']),
);

const RunKindSchema = bindingSchema<RunKind>()(Schema.Literals(['due', 'one', 'rule']));

export const InputKindSchema = bindingSchema<InputKind>()(Schema.Literals(['typed', 'spoken']));

const GapViewSchema = bindingSchema<GapView>()(Schema.Struct({ start: Count, end: Count }));

const GapSentenceViewSchema = bindingSchema<GapSentenceView>()(
  Schema.Struct({
    words: Schema.Array(Schema.NullOr(Schema.String)),
    gaps: Schema.Array(GapViewSchema),
  }),
);

const ExerciseResultSchema = bindingSchema<ExerciseResult>()(
  Schema.Struct({
    attempt_id: Schema.Int,
    outcome: AttemptOutcomeSchema,
    note: Schema.String,
    keep: Schema.String,
    lesson: Schema.String,
    can_check: Schema.Boolean,
    retried: Schema.Boolean,
    retry_note: Schema.NullOr(Schema.String),
    check_failed: Schema.Boolean,
  }),
);

export const ExerciseViewSchema = bindingSchema<ExerciseView>()(
  Schema.Struct({
    position: Count,
    mistake_id: Schema.Int,
    step: Count,
    rule_key: Schema.NullOr(RuleKeySchema),
    question: Schema.String,
    said: Schema.String,
    options: Schema.Array(Schema.String),
    sentence: Schema.NullOr(GapSentenceViewSchema),
    result: Schema.NullOr(ExerciseResultSchema),
  }),
);

export const RunViewSchema = bindingSchema<RunView>()(
  Schema.Struct({
    run_id: Schema.Int,
    kind: RunKindSchema,
    finished: Schema.Boolean,
    items: Schema.Array(ExerciseViewSchema),
  }),
);

const LockInPhaseSchema = bindingSchema<LockInPhase>()(
  Schema.Literals(['not_started', 'in_progress', 'done']),
);

const LockInPreviewSchema = bindingSchema<LockInPreview>()(
  Schema.Struct({
    mistake_id: Schema.Int,
    rule_title: Schema.NullOr(Schema.String),
    said: Schema.String,
    corrected: Schema.String,
  }),
);

const LockInSheetLineSchema = bindingSchema<LockInSheetLine>()(
  Schema.Struct({ said: Schema.String, corrected: Schema.String }),
);

const LockInSheetSchema = bindingSchema<LockInSheet>()(
  Schema.Struct({
    rule_key: RuleKeySchema,
    title: Schema.String,
    summary: Schema.String,
    lines: Schema.Array(LockInSheetLineSchema),
  }),
);

export const LockInOfferSchema = bindingSchema<LockInOffer>()(
  Schema.Struct({
    session_id: Schema.Int,
    phase: LockInPhaseSchema,
    round: Schema.NullOr(Count),
    minutes: Count,
    mistakes: Schema.Array(LockInPreviewSchema),
    sheets: Schema.Array(LockInSheetSchema),
  }),
);

const LockInCardViewSchema = bindingSchema<LockInCardView>()(
  Schema.Struct({
    mistake_id: Schema.Int,
    round: Count,
    is_retry: Schema.Boolean,
    question: Schema.String,
    said: Schema.String,
    options: Schema.Array(Schema.String),
    sentence: Schema.NullOr(GapSentenceViewSchema),
  }),
);

const LockInSummaryItemSchema = bindingSchema<LockInSummaryItem>()(
  Schema.Struct({
    mistake_id: Schema.Int,
    said: Schema.String,
    corrected: Schema.String,
    first_try: Schema.Array(Schema.Boolean),
    step: Count,
  }),
);

export const LockInViewSchema = bindingSchema<LockInView>()(
  Schema.Struct({
    lock_in_id: Schema.Int,
    session_id: Schema.Int,
    finished: Schema.Boolean,
    round: Count,
    position: Count,
    round_total: Count,
    card: Schema.NullOr(LockInCardViewSchema),
    summary: Schema.NullOr(Schema.Array(LockInSummaryItemSchema)),
  }),
);

const LockInResultSchema = bindingSchema<LockInResult>()(
  Schema.Struct({
    passed: Schema.Boolean,
    is_retry: Schema.Boolean,
    note: Schema.String,
    keep: Schema.String,
    lesson: Schema.String,
    retry_queued: Schema.Boolean,
  }),
);

export const LockInAnsweredSchema = bindingSchema<LockInAnswered>()(
  Schema.Struct({ result: LockInResultSchema, view: LockInViewSchema }),
);
