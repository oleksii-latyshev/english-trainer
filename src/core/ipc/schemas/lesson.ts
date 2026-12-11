import { Schema } from 'effect';
import type { DailyLessonView } from '../bindings/DailyLessonView';
import type { LessonPace } from '../bindings/LessonPace';
import type { LessonStep } from '../bindings/LessonStep';
import type { RetellPlan } from '../bindings/RetellPlan';
import type { StepStatus } from '../bindings/StepStatus';
import type { StepView } from '../bindings/StepView';
import { bindingSchema } from './binding-schema';

const Count = Schema.Int.check(Schema.isGreaterThanOrEqualTo(0));

const LessonStepSchema = bindingSchema<LessonStep>()(
  Schema.Literals(['fix_yesterday', 'talk', 'debrief', 'lock_in', 'retell', 'result']),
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

export const DailyLessonViewSchema = bindingSchema<DailyLessonView>()(
  Schema.Struct({
    day: Schema.String,
    current: LessonStepSchema,
    steps: Schema.Array(StepViewSchema),
    session_id: Schema.NullOr(Count),
    retell: RetellPlanSchema,
    retell_words_per_minute: Schema.NullOr(Count),
  }),
);
