import { Schema } from 'effect';
import type { ConnectorCard } from '../bindings/ConnectorCard';
import type { ConnectorTrend } from '../bindings/ConnectorTrend';
import type { CrutchCard } from '../bindings/CrutchCard';
import type { CrutchExample } from '../bindings/CrutchExample';
import type { CrutchTrend } from '../bindings/CrutchTrend';
import { bindingSchema } from './binding-schema';
import { CalqueSourceSchema } from './calque';

const Count = Schema.Int.check(Schema.isGreaterThanOrEqualTo(0));
const Rate = Schema.Number.check(Schema.isGreaterThanOrEqualTo(0));

const CrutchExampleSchema = bindingSchema<CrutchExample>()(
  Schema.Struct({
    before: Schema.String,
    said_phrase: Schema.String,
    replacement: Schema.String,
    after: Schema.String,
  }),
);

export const CrutchCardSchema = bindingSchema<CrutchCard>()(
  Schema.Struct({
    phrase: Schema.String,
    why: Schema.String,
    calque: Schema.NullOr(CalqueSourceSchema),
    replacements: Schema.Array(Schema.String),
    in_session: Count,
    trend: Schema.Array(Count),
    example: Schema.NullOr(CrutchExampleSchema),
    calm_conversations: Count,
    calm_needed: Count,
    is_done: Schema.Boolean,
    since: Schema.String,
  }),
);

export const CrutchTrendSchema = bindingSchema<CrutchTrend>()(
  Schema.Struct({
    phrase: Schema.String,
    replacement: Schema.String,
    per_100_words: Schema.Array(Schema.NullOr(Rate)),
    is_done: Schema.Boolean,
    done_on: Schema.NullOr(Schema.String),
    calm_conversations: Count,
    calm_needed: Count,
  }),
);

export const ConnectorCardSchema = bindingSchema<ConnectorCard>()(
  Schema.Struct({
    word: Schema.String,
    why: Schema.String,
    example: Schema.String,
    in_session: Count,
    aim: Count,
    trend: Schema.Array(Count),
    streak: Count,
    needed: Count,
    is_done: Schema.Boolean,
    since: Schema.String,
  }),
);

export const ConnectorTrendSchema = bindingSchema<ConnectorTrend>()(
  Schema.Struct({
    word: Schema.String,
    per_100_words: Schema.Array(Schema.NullOr(Rate)),
    is_done: Schema.Boolean,
    done_on: Schema.NullOr(Schema.String),
    streak: Count,
    needed: Count,
  }),
);
