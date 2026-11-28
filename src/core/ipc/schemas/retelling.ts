import { Schema } from 'effect';
import type { RetellMetric } from '../bindings/RetellMetric';
import type { RetellMetricKind } from '../bindings/RetellMetricKind';
import type { RetellOutcome } from '../bindings/RetellOutcome';
import type { RetellResult } from '../bindings/RetellResult';
import { bindingSchema } from './binding-schema';

const RetellMetricKindSchema = bindingSchema<RetellMetricKind>()(
  Schema.Literals(['pace', 'pauses', 'fillers', 'content']),
);

const RetellMetricSchema = bindingSchema<RetellMetric>()(
  Schema.Struct({
    kind: RetellMetricKindSchema,
    label: Schema.String,
    unit: Schema.String,
    values: Schema.Array(Schema.Number),
    reading: Schema.String,
  }),
);

const RetellResultSchema = bindingSchema<RetellResult>()(
  Schema.Struct({ metrics: Schema.Array(RetellMetricSchema) }),
);

export const RetellOutcomeSchema = bindingSchema<RetellOutcome>()(
  Schema.Struct({
    session_id: Schema.Int.check(Schema.isGreaterThan(0)),
    result: RetellResultSchema,
  }),
);
