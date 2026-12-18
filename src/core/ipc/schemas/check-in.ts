import { Schema } from 'effect';
import type { CheckInOverview } from '../bindings/CheckInOverview';
import type { CheckInSettings } from '../bindings/CheckInSettings';
import type { ConstructionCard } from '../bindings/ConstructionCard';
import type { FocusCard } from '../bindings/FocusCard';
import type { HourPhrase } from '../bindings/HourPhrase';
import type { HourSource } from '../bindings/HourSource';
import type { MarkedExample } from '../bindings/MarkedExample';
import type { PromptStatus } from '../bindings/PromptStatus';
import type { PromptsPerDay } from '../bindings/PromptsPerDay';
import type { SayItCheck } from '../bindings/SayItCheck';
import type { SayItPrompt } from '../bindings/SayItPrompt';
import type { SelfTalkFix } from '../bindings/SelfTalkFix';
import type { SelfTalkResult } from '../bindings/SelfTalkResult';
import type { TargetKind } from '../bindings/TargetKind';
import { bindingSchema } from './binding-schema';
import { CalqueSourceSchema } from './calque';
import { ContrastLineSchema } from './mistakes';

const Minute = Schema.Int.check(Schema.isBetween({ minimum: 0, maximum: 1439 }));

const PromptsPerDaySchema = bindingSchema<PromptsPerDay>()(
  Schema.Literals(['rarely', 'sometimes', 'often']),
);

export const CheckInSettingsSchema = bindingSchema<CheckInSettings>()(
  Schema.Struct({
    nudges: Schema.Boolean,
    per_day: PromptsPerDaySchema,
    quiet_from_minute: Minute,
    quiet_to_minute: Minute,
    weekdays_only: Schema.Boolean,
    app_kind_questions: Schema.Boolean,
    card: Schema.Boolean,
  }),
);

export const CardKindSchema = Schema.Literals(['construction', 'self_talk']);

const ConstructionCardSchema = bindingSchema<ConstructionCard>()(
  Schema.Struct({
    id: Schema.String,
    text: Schema.String,
    meaning: Schema.String,
    when: Schema.String,
    example: Schema.String,
  }),
);

const FocusCardSchema = bindingSchema<FocusCard>()(
  Schema.Struct({ title: Schema.String, summary: Schema.String }),
);

const HourSourceSchema = bindingSchema<HourSource>()(
  Schema.Literals(['today', 'due', 'construction']),
);

const MarkedExampleSchema = bindingSchema<MarkedExample>()(
  Schema.Struct({ before: Schema.String, mark: Schema.String, after: Schema.String }),
);

const HourPhraseSchema = bindingSchema<HourPhrase>()(
  Schema.Struct({
    hour: Schema.Int,
    phrase: Schema.String,
    meaning: Schema.String,
    when: Schema.NullOr(Schema.String),
    example: Schema.NullOr(MarkedExampleSchema),
    source: HourSourceSchema,
    position: Schema.Int,
    of: Schema.Int,
  }),
);

const PromptStatusSchema = bindingSchema<PromptStatus>()(
  Schema.Union([
    Schema.Struct({ kind: Schema.Literal('on') }),
    Schema.Struct({ kind: Schema.Literal('off') }),
    Schema.Struct({ kind: Schema.Literal('busy'), until_ms: Schema.Int }),
    Schema.Struct({ kind: Schema.Literal('focus') }),
    Schema.Struct({ kind: Schema.Literal('quiet_hours'), until_minute: Minute }),
    Schema.Struct({ kind: Schema.Literal('done_for_today') }),
    Schema.Struct({ kind: Schema.Literal('weekend') }),
  ]),
);

export const CheckInOverviewSchema = bindingSchema<CheckInOverview>()(
  Schema.Struct({
    settings: CheckInSettingsSchema,
    construction: ConstructionCardSchema,
    phrase_of_hour: HourPhraseSchema,
    focus: Schema.NullOr(FocusCardSchema),
    snoozed_until_ms: Schema.NullOr(Schema.Int),
    prompt_status: PromptStatusSchema,
    self_talk_question: Schema.NullOr(Schema.String),
  }),
);

const SelfTalkFixSchema = bindingSchema<SelfTalkFix>()(
  Schema.Struct({
    said: Schema.String,
    better: Schema.String,
    why: Schema.String,
    contrast: Schema.Array(ContrastLineSchema),
    calque: Schema.NullOr(CalqueSourceSchema),
  }),
);

export const SelfTalkResultSchema = bindingSchema<SelfTalkResult>()(
  Schema.Struct({ fixes: Schema.Array(SelfTalkFixSchema) }),
);

const TargetKindSchema = bindingSchema<TargetKind>()(Schema.Literals(['phrase', 'rule']));

export const SayItPromptSchema = bindingSchema<SayItPrompt>()(
  Schema.Struct({
    id: Schema.Int,
    cue: Schema.String,
    target: Schema.String,
    target_kind: TargetKindSchema,
  }),
);

export const SayItCheckSchema = bindingSchema<SayItCheck>()(
  Schema.Struct({
    passed: Schema.Boolean,
    answer: Schema.String,
    natural: Schema.String,
    why: Schema.NullOr(Schema.String),
    counted: Schema.Boolean,
  }),
);
