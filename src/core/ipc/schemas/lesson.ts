import { Schema } from 'effect';
import type { DailyLessonView } from '../bindings/DailyLessonView';
import type { FixHeard } from '../bindings/FixHeard';
import type { HeardFix } from '../bindings/HeardFix';
import type { LessonLength } from '../bindings/LessonLength';
import type { LessonPace } from '../bindings/LessonPace';
import type { LessonPhrase } from '../bindings/LessonPhrase';
import type { LessonStep } from '../bindings/LessonStep';
import type { RetellPlan } from '../bindings/RetellPlan';
import type { SayAgainView } from '../bindings/SayAgainView';
import type { StepStatus } from '../bindings/StepStatus';
import type { StepView } from '../bindings/StepView';
import type { TomorrowFix } from '../bindings/TomorrowFix';
import { bindingSchema } from './binding-schema';

const Count = Schema.Int.check(Schema.isGreaterThanOrEqualTo(0));

const LessonStepSchema = bindingSchema<LessonStep>()(
  Schema.Literals([
    'fix_yesterday',
    'phrases',
    'listen',
    'talk',
    'debrief',
    'lock_in',
    'retell',
    'write',
    'result',
  ]),
);

export const LessonLengthSchema = bindingSchema<LessonLength>()(
  Schema.Literals(['standard', 'long']),
);

const StepStatusSchema = bindingSchema<StepStatus>()(
  Schema.Literals(['pending', 'done', 'skipped', 'not_needed']),
);

const StepViewSchema = bindingSchema<StepView>()(
  Schema.Struct({ step: LessonStepSchema, status: StepStatusSchema }),
);

const LessonPaceSchema = bindingSchema<LessonPace>()(
  Schema.Struct({ recent: Count, target: Count }),
);

const RetellPlanSchema = bindingSchema<RetellPlan>()(
  Schema.Struct({
    prompt: Schema.String,
    from_conversation: Schema.Boolean,
    round_seconds: Schema.Array(Count),
    pace: Schema.NullOr(LessonPaceSchema),
    is_below_target: Schema.Boolean,
  }),
);

const FixHeardSchema = bindingSchema<FixHeard>()(
  Schema.Literals(['kept', 'came_back', 'not_said']),
);

const HeardFixSchema = bindingSchema<HeardFix>()(
  Schema.Struct({
    mistake_id: Schema.Int,
    said: Schema.String,
    corrected: Schema.String,
    heard: FixHeardSchema,
  }),
);

const SayAgainViewSchema = bindingSchema<SayAgainView>()(
  Schema.Struct({
    pace_before: Schema.NullOr(Count),
    pace_after: Count,
    fixes: Schema.Array(HeardFixSchema),
  }),
);

const LessonPhraseSchema = bindingSchema<LessonPhrase>()(
  Schema.Struct({
    phrase: Schema.String,
    meaning: Schema.String,
    in_conversation: Schema.NullOr(Schema.String),
    in_say_again: Schema.NullOr(Schema.String),
  }),
);

const TomorrowFixSchema = bindingSchema<TomorrowFix>()(
  Schema.Struct({
    mistake_id: Schema.Int,
    said: Schema.String,
    corrected: Schema.String,
    came_back: Schema.Boolean,
  }),
);

export const DailyLessonViewSchema = bindingSchema<DailyLessonView>()(
  Schema.Struct({
    day: Schema.String,
    length: LessonLengthSchema,
    current: LessonStepSchema,
    steps: Schema.Array(StepViewSchema),
    session_id: Schema.NullOr(Count),
    retell: RetellPlanSchema,
    retell_words_per_minute: Schema.NullOr(Count),
    say_again: Schema.NullOr(SayAgainViewSchema),
    phrases: Schema.Array(LessonPhraseSchema),
    tomorrow: Schema.Array(TomorrowFixSchema),
  }),
);
