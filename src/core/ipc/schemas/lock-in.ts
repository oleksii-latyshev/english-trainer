import { Schema } from 'effect';
import type { AnswerContext } from '../bindings/AnswerContext';
import type { DebriefSelfFix } from '../bindings/DebriefSelfFix';
import type { DiffMark } from '../bindings/DiffMark';
import type { DiffWord } from '../bindings/DiffWord';
import type { FixReason } from '../bindings/FixReason';
import type { FixYesterdayCard } from '../bindings/FixYesterdayCard';
import type { FixYesterdayView } from '../bindings/FixYesterdayView';
import type { FlaggedWord } from '../bindings/FlaggedWord';
import type { HintKind } from '../bindings/HintKind';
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
import type { SaidAloud } from '../bindings/SaidAloud';
import type { SelfFixPrompt } from '../bindings/SelfFixPrompt';
import type { SelfFixResult } from '../bindings/SelfFixResult';
import { bindingSchema } from './binding-schema';
import { CalqueSourceSchema } from './calque';
import { ContrastLineSchema, GapSentenceViewSchema, RuleKeySchema } from './mistakes';

const Count = Schema.Int.check(Schema.isGreaterThanOrEqualTo(0));

const AnswerContextSchema = bindingSchema<AnswerContext>()(
  Schema.Struct({ before: Schema.String, after: Schema.String }),
);

const DiffMarkSchema = bindingSchema<DiffMark>()(Schema.Literals(['kept', 'wrong', 'missing']));

export const DiffWordSchema = bindingSchema<DiffWord>()(
  Schema.Struct({ text: Schema.String, mark: DiffMarkSchema }),
);

const HintKindSchema = bindingSchema<HintKind>()(
  Schema.Literals([
    'tense',
    'word_order',
    'preposition',
    'article',
    'agreement',
    'verb_form',
    'word_form',
    'collocation',
    'word_choice',
    'grammar',
  ]),
);

const FlaggedWordSchema = bindingSchema<FlaggedWord>()(
  Schema.Struct({ text: Schema.String, flagged: Schema.Boolean }),
);

const SelfFixPromptSchema = bindingSchema<SelfFixPrompt>()(
  Schema.Struct({
    mistake_id: Schema.Int,
    question: Schema.String,
    context: Schema.NullOr(AnswerContextSchema),
    said_words: Schema.Array(FlaggedWordSchema),
    hint_kind: HintKindSchema,
    hint_label: Schema.String,
    hint_line: Schema.String,
    prefill: Schema.String,
  }),
);

const SelfFixResultSchema = bindingSchema<SelfFixResult>()(
  Schema.Struct({
    passed: Schema.Boolean,
    shown: Schema.Boolean,
    note: Schema.String,
    keep: Schema.String,
    typed: Schema.NullOr(Schema.Array(DiffWordSchema)),
    explanation: Schema.String,
    contrast: Schema.Array(ContrastLineSchema),
    new_step: Schema.NullOr(Count),
  }),
);

export const DebriefSelfFixSchema = bindingSchema<DebriefSelfFix>()(
  Schema.Struct({
    prompt: SelfFixPromptSchema,
    result: Schema.NullOr(SelfFixResultSchema),
  }),
);

const SaidAloudSchema = bindingSchema<SaidAloud>()(
  Schema.Struct({ heard: Schema.NullOr(Schema.String), passed: Schema.Boolean }),
);

const FixYesterdayCardSchema = bindingSchema<FixYesterdayCard>()(
  Schema.Struct({
    position: Count,
    prompt: SelfFixPromptSchema,
    result: Schema.NullOr(SelfFixResultSchema),
    said: Schema.NullOr(SaidAloudSchema),
  }),
);

export const FixYesterdayViewSchema = bindingSchema<FixYesterdayView>()(
  Schema.Struct({ cards: Schema.Array(FixYesterdayCardSchema) }),
);

const LockInPhaseSchema = bindingSchema<LockInPhase>()(
  Schema.Literals(['not_started', 'in_progress', 'done']),
);

const FixReasonSchema = bindingSchema<FixReason>()(
  Schema.Literals(['phrase_of_the_week', 'repeated', 'came_back']),
);

const LockInPreviewSchema = bindingSchema<LockInPreview>()(
  Schema.Struct({
    mistake_id: Schema.Int,
    rule_title: Schema.NullOr(Schema.String),
    said: Schema.String,
    corrected: Schema.String,
    explanation: Schema.String,
    reason: Schema.NullOr(FixReasonSchema),
  }),
);

const LockInSheetLineSchema = bindingSchema<LockInSheetLine>()(
  Schema.Struct({
    said: Schema.String,
    corrected: Schema.String,
    explanation: Schema.String,
    contrast: Schema.Array(ContrastLineSchema),
    calque: Schema.NullOr(CalqueSourceSchema),
  }),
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
    has_fix_round: Schema.Boolean,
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
    context: Schema.NullOr(AnswerContextSchema),
    options: Schema.Array(Schema.String),
    sentence: Schema.NullOr(GapSentenceViewSchema),
    fix: Schema.NullOr(SelfFixPromptSchema),
  }),
);

const LockInSummaryItemSchema = bindingSchema<LockInSummaryItem>()(
  Schema.Struct({
    mistake_id: Schema.Int,
    said: Schema.String,
    corrected: Schema.String,
    first_try: Schema.Array(Schema.Boolean),
    self_fixed: Schema.NullOr(Schema.Boolean),
    step: Count,
  }),
);

export const LockInViewSchema = bindingSchema<LockInView>()(
  Schema.Struct({
    lock_in_id: Schema.Int,
    session_id: Schema.Int,
    finished: Schema.Boolean,
    has_fix_round: Schema.Boolean,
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
    shown: Schema.Boolean,
    is_retry: Schema.Boolean,
    note: Schema.String,
    keep: Schema.String,
    typed: Schema.NullOr(Schema.Array(DiffWordSchema)),
    said: Schema.NullOr(Schema.Array(DiffWordSchema)),
    explanation: Schema.String,
    contrast: Schema.Array(ContrastLineSchema),
    calque: Schema.NullOr(CalqueSourceSchema),
    retry_queued: Schema.Boolean,
  }),
);

export const LockInAnsweredSchema = bindingSchema<LockInAnswered>()(
  Schema.Struct({ result: LockInResultSchema, view: LockInViewSchema }),
);
