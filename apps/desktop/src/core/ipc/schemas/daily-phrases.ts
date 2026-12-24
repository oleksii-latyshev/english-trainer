import { Schema } from 'effect';
import type { BuildPrompt } from '../bindings/BuildPrompt';
import type { DailyPhrasesView } from '../bindings/DailyPhrasesView';
import type { EarlierPhraseView } from '../bindings/EarlierPhraseView';
import type { EarlierResult } from '../bindings/EarlierResult';
import type { NextPhraseStep } from '../bindings/NextPhraseStep';
import type { PhraseCardView } from '../bindings/PhraseCardView';
import type { PhraseGap } from '../bindings/PhraseGap';
import type { PhraseMaterial } from '../bindings/PhraseMaterial';
import type { PhraseSource } from '../bindings/PhraseSource';
import type { PhraseStage } from '../bindings/PhraseStage';
import type { StageResult } from '../bindings/StageResult';
import type { TodayPhrase } from '../bindings/TodayPhrase';
import type { UseResult } from '../bindings/UseResult';
import { bindingSchema } from './binding-schema';

const Count = Schema.Int.check(Schema.isGreaterThanOrEqualTo(0));

const PhraseStageSchema = bindingSchema<PhraseStage>()(
  Schema.Literals(['meet', 'build', 'fill', 'use']),
);

const PhraseSourceSchema = bindingSchema<PhraseSource>()(
  Schema.Literals([
    'word_gap',
    'calque',
    'plain_word',
    'linking_word',
    'upgrade',
    'debrief',
    'topic',
  ]),
);

const PhraseGapSchema = bindingSchema<PhraseGap>()(
  Schema.Struct({ before: Schema.String, answer: Schema.String, after: Schema.String }),
);

const PhraseMaterialSchema = bindingSchema<PhraseMaterial>()(
  Schema.Struct({
    phrase: Schema.String,
    source: PhraseSourceSchema,
    source_note: Schema.NullOr(Schema.String),
    said: Schema.NullOr(Schema.String),
    better: Schema.NullOr(Schema.String),
    meaning: Schema.String,
    when: Schema.NullOr(Schema.String),
    not_when: Schema.NullOr(Schema.String),
    pattern: Schema.NullOr(Schema.String),
    collocations: Schema.Array(Schema.String),
    examples: Schema.Array(Schema.String),
    forms: Schema.Array(Schema.String),
    build_sentence: Schema.String,
    build_words: Schema.Array(Schema.String),
    build_accepted: Schema.Array(Schema.String),
    build_distractors: Schema.Array(Schema.String),
    gap: PhraseGapSchema,
    hint: Schema.String,
    question: Schema.String,
    session_id: Schema.NullOr(Count),
  }),
);

const StageResultSchema = bindingSchema<StageResult>()(
  Schema.Struct({ passed: Schema.Boolean, answer: Schema.NullOr(Schema.String) }),
);

const UseResultSchema = bindingSchema<UseResult>()(
  Schema.Struct({
    answer: Schema.NullOr(Schema.String),
    used: Schema.Boolean,
    tries: Count,
    done: Schema.Boolean,
  }),
);

const BuildPromptSchema = bindingSchema<BuildPrompt>()(
  Schema.Struct({ text: Schema.String, native_language: Schema.NullOr(Schema.String) }),
);

const PhraseCardViewSchema = bindingSchema<PhraseCardView>()(
  Schema.Struct({
    position: Count,
    material: PhraseMaterialSchema,
    build_prompt: BuildPromptSchema,
    met: Schema.Boolean,
    build: Schema.NullOr(StageResultSchema),
    fill: Schema.NullOr(StageResultSchema),
    use_result: UseResultSchema,
  }),
);

const EarlierResultSchema = bindingSchema<EarlierResult>()(
  Schema.Struct({
    answer: Schema.NullOr(Schema.String),
    used: Schema.Boolean,
    counted: Schema.Boolean,
  }),
);

const EarlierPhraseViewSchema = bindingSchema<EarlierPhraseView>()(
  Schema.Struct({
    position: Count,
    phrase: Schema.String,
    forms: Schema.Array(Schema.String),
    prompt: BuildPromptSchema,
    sentence: Schema.String,
    result: Schema.NullOr(EarlierResultSchema),
  }),
);

const NextPhraseStepSchema = bindingSchema<NextPhraseStep>()(
  Schema.Struct({ position: Count, stage: PhraseStageSchema }),
);

export const DailyPhrasesViewSchema = bindingSchema<DailyPhrasesView>()(
  Schema.Struct({
    earlier: Schema.Array(EarlierPhraseViewSchema),
    entries: Schema.Array(PhraseCardViewSchema),
    next: Schema.NullOr(NextPhraseStepSchema),
  }),
);

export const TodayPhraseSchema = bindingSchema<TodayPhrase>()(
  Schema.Struct({
    phrase: Schema.String,
    forms: Schema.Array(Schema.String),
    meaning: Schema.String,
    when: Schema.NullOr(Schema.String),
    example: Schema.NullOr(Schema.String),
    source: PhraseSourceSchema,
    use_answer: Schema.NullOr(Schema.String),
    used: Schema.Boolean,
  }),
);
