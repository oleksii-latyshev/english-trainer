import { Schema } from 'effect';
import type { ConversationPace } from '../bindings/ConversationPace';
import type { HabitTrend } from '../bindings/HabitTrend';
import type { MistakeTrend } from '../bindings/MistakeTrend';
import type { OwnSpeechExample } from '../bindings/OwnSpeechExample';
import type { OwnSpeechTrend } from '../bindings/OwnSpeechTrend';
import type { PaceTrend } from '../bindings/PaceTrend';
import type { Progress } from '../bindings/Progress';
import type { RuleAfter } from '../bindings/RuleAfter';
import type { RuleChange } from '../bindings/RuleChange';
import type { RuleExample } from '../bindings/RuleExample';
import type { SpeakingTrend } from '../bindings/SpeakingTrend';
import { bindingSchema } from './binding-schema';
import { ConnectorTrendSchema, CrutchTrendSchema } from './crutch';

const Count = Schema.Int.check(Schema.isGreaterThanOrEqualTo(0));
const Rate = Schema.Number.check(Schema.isGreaterThanOrEqualTo(0));

const RuleExampleSchema = bindingSchema<RuleExample>()(
  Schema.Struct({ said: Schema.String, more_natural: Schema.String, date: Schema.String }),
);

const RuleAfterSchema = bindingSchema<RuleAfter>()(
  Schema.Struct({ said: Schema.String, date: Schema.String }),
);

const RuleChangeSchema = bindingSchema<RuleChange>()(
  Schema.Struct({
    title: Schema.String,
    earlier_per_100_words: Rate,
    recent_per_100_words: Rate,
    weeks_seen: Count,
    example: RuleExampleSchema,
    after: Schema.NullOr(RuleAfterSchema),
  }),
);

const MistakeTrendSchema = bindingSchema<MistakeTrend>()(
  Schema.Struct({
    per_100_words: Schema.Array(Schema.NullOr(Rate)),
    improved: Schema.NullOr(RuleChangeSchema),
    recurring: Schema.NullOr(RuleChangeSchema),
  }),
);

const OwnSpeechExampleSchema = bindingSchema<OwnSpeechExample>()(
  Schema.Struct({ phrase: Schema.String, date: Schema.String }),
);

const OwnSpeechTrendSchema = bindingSchema<OwnSpeechTrend>()(
  Schema.Struct({
    per_week: Schema.Array(Schema.NullOr(Count)),
    latest: Schema.Array(OwnSpeechExampleSchema),
  }),
);

const HabitTrendSchema = bindingSchema<HabitTrend>()(
  Schema.Struct({ word: Schema.String, per_100_words: Schema.Array(Schema.NullOr(Rate)) }),
);

const SpeakingTrendSchema = bindingSchema<SpeakingTrend>()(
  Schema.Struct({
    minutes: Schema.Array(Schema.NullOr(Count)),
    average_answer_words: Schema.Array(Schema.NullOr(Rate)),
  }),
);

const ConversationPaceSchema = bindingSchema<ConversationPace>()(
  Schema.Struct({ session_id: Count, date: Schema.String, words_per_minute: Count }),
);

const PaceTrendSchema = bindingSchema<PaceTrend>()(
  Schema.Struct({
    per_week: Schema.Array(Schema.NullOr(Count)),
    conversations: Schema.Array(ConversationPaceSchema),
    recent: Schema.NullOr(Count),
    target: Count,
    is_below_target: Schema.Boolean,
  }),
);

export const ProgressSchema = bindingSchema<Progress>()(
  Schema.Struct({
    week_starts: Schema.Array(Schema.String),
    mistakes: MistakeTrendSchema,
    own_speech: OwnSpeechTrendSchema,
    habits: Schema.Array(HabitTrendSchema),
    crutches: Schema.Array(CrutchTrendSchema),
    connectors: Schema.Array(ConnectorTrendSchema),
    speaking: SpeakingTrendSchema,
    pace: PaceTrendSchema,
  }),
);
