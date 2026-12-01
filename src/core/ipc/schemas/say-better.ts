import { Schema } from 'effect';
import type { RehearsalCard } from '../bindings/RehearsalCard';
import type { RehearsalResult } from '../bindings/RehearsalResult';
import type { RehearsalRun } from '../bindings/RehearsalRun';
import type { SayBetterCard } from '../bindings/SayBetterCard';
import type { SayBetterOverview } from '../bindings/SayBetterOverview';
import type { SayBetterResult } from '../bindings/SayBetterResult';
import type { SayBetterRun } from '../bindings/SayBetterRun';
import { bindingSchema } from './binding-schema';
import { AttemptComparisonSchema } from './practice-session';

const Count = Schema.Int.check(Schema.isGreaterThanOrEqualTo(0));
const Identifier = Schema.Int.check(Schema.isGreaterThan(0));

export const SayBetterOverviewSchema = bindingSchema<SayBetterOverview>()(
  Schema.Struct({ due_count: Count }),
);

const SayBetterCardSchema = bindingSchema<SayBetterCard>()(
  Schema.Struct({
    session_id: Identifier,
    sequence: Identifier,
    question: Schema.String,
    said: Schema.String,
  }),
);

export const SayBetterRunSchema = bindingSchema<SayBetterRun>()(
  Schema.Struct({ cards: Schema.Array(SayBetterCardSchema) }),
);

export const SayBetterResultSchema = bindingSchema<SayBetterResult>()(
  Schema.Struct({
    passed: Schema.Boolean,
    left_queue: Schema.Boolean,
    comes_back_in_days: Schema.NullOr(Count),
    comparison: AttemptComparisonSchema,
  }),
);

const RehearsalCardSchema = bindingSchema<RehearsalCard>()(
  Schema.Struct({
    session_id: Identifier,
    sequence: Identifier,
    question: Schema.String,
    said: Schema.String,
    better: Schema.String,
    phrases: Schema.Array(Schema.String),
  }),
);

export const RehearsalRunSchema = bindingSchema<RehearsalRun>()(
  Schema.Struct({ cards: Schema.Array(RehearsalCardSchema) }),
);

export const RehearsalResultSchema = bindingSchema<RehearsalResult>()(
  Schema.Struct({
    passed: Schema.Boolean,
    comes_back_in_days: Schema.NullOr(Count),
    comparison: AttemptComparisonSchema,
  }),
);
