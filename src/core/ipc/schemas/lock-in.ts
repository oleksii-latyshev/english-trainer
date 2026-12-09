import { Schema } from 'effect';
import type { AnswerContext } from '../bindings/AnswerContext';
import type { DiffMark } from '../bindings/DiffMark';
import type { DiffWord } from '../bindings/DiffWord';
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
    typed: Schema.NullOr(Schema.Array(DiffWordSchema)),
    explanation: Schema.String,
    contrast: Schema.Array(ContrastLineSchema),
    calque: Schema.NullOr(CalqueSourceSchema),
    retry_queued: Schema.Boolean,
  }),
);

export const LockInAnsweredSchema = bindingSchema<LockInAnswered>()(
  Schema.Struct({ result: LockInResultSchema, view: LockInViewSchema }),
);
