import { Schema } from 'effect';
import type { DrillAttemptView } from '../bindings/DrillAttemptView';
import type { DrillState } from '../bindings/DrillState';
import type { DrillStep } from '../bindings/DrillStep';
import type { ExampleView } from '../bindings/ExampleView';
import type { NextDrillStep } from '../bindings/NextDrillStep';
import type { PhraseDrillAnswered } from '../bindings/PhraseDrillAnswered';
import type { PhraseDrillItem } from '../bindings/PhraseDrillItem';
import type { PhraseDrillsUpdated } from '../bindings/PhraseDrillsUpdated';
import type { PhraseDrillView } from '../bindings/PhraseDrillView';
import type { PhraseTranslation } from '../bindings/PhraseTranslation';
import type { SayWord } from '../bindings/SayWord';
import { bindingSchema } from './binding-schema';
import { DiffWordSchema } from './mistakes';

const Count = Schema.Int.check(Schema.isGreaterThanOrEqualTo(0));

export const PHRASE_DRILLS_UPDATED_EVENT = 'phrase-drills-updated';

const DrillStepSchema = bindingSchema<DrillStep>()(Schema.Literals(['learn', 'fill', 'say']));

const DrillStateSchema = bindingSchema<DrillState>()(
  Schema.Literals(['preparing', 'failed', 'ready', 'empty']),
);

const ExampleViewSchema = bindingSchema<ExampleView>()(
  Schema.Struct({ before: Schema.String, phrase: Schema.String, after: Schema.String }),
);

const PhraseDrillItemSchema = bindingSchema<PhraseDrillItem>()(
  Schema.Struct({
    key: Schema.String,
    phrase: Schema.String,
    said: Schema.NullOr(Schema.String),
    meaning: Schema.String,
    when: Schema.String,
    not_when: Schema.String,
    examples: Schema.Array(ExampleViewSchema),
    gap_before: Schema.String,
    gap_after: Schema.String,
    question: Schema.String,
    first_try: Schema.NullOr(Schema.Boolean),
  }),
);

const DrillAttemptViewSchema = bindingSchema<DrillAttemptView>()(
  Schema.Struct({
    item: Count,
    step: DrillStepSchema,
    try_number: Count,
    passed: Schema.Boolean,
  }),
);

const NextDrillStepSchema = bindingSchema<NextDrillStep>()(
  Schema.Struct({ item: Count, step: DrillStepSchema, try_number: Count }),
);

export const PhraseDrillViewSchema = bindingSchema<PhraseDrillView>()(
  Schema.Struct({
    session_id: Schema.NullOr(Schema.Int),
    state: DrillStateSchema,
    items: Schema.Array(PhraseDrillItemSchema),
    attempts: Schema.Array(DrillAttemptViewSchema),
    next: Schema.NullOr(NextDrillStepSchema),
  }),
);

const SayWordSchema = bindingSchema<SayWord>()(
  Schema.Struct({ text: Schema.String, said: Schema.Boolean }),
);

export const PhraseDrillAnsweredSchema = bindingSchema<PhraseDrillAnswered>()(
  Schema.Struct({
    passed: Schema.Boolean,
    diff: Schema.Array(DiffWordSchema),
    words: Schema.Array(SayWordSchema),
    heard: Schema.NullOr(Schema.String),
    expected: Schema.NullOr(Schema.String),
    comes_back: Schema.Boolean,
    next: Schema.NullOr(NextDrillStepSchema),
  }),
);

export const PhraseDrillsUpdatedSchema = bindingSchema<PhraseDrillsUpdated>()(
  Schema.Struct({ session_id: Schema.Int, state: DrillStateSchema }),
);

export const PhraseTranslationSchema = bindingSchema<PhraseTranslation>()(
  Schema.Struct({ native_language: Schema.String, translation: Schema.String }),
);
