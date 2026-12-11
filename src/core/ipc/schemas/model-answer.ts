import { Schema } from 'effect';
import type { ModelAnswerStatus } from '../bindings/ModelAnswerStatus';
import type { ModelAnswerView } from '../bindings/ModelAnswerView';
import type { ShadowTake } from '../bindings/ShadowTake';
import type { ShadowWord } from '../bindings/ShadowWord';
import { bindingSchema } from './binding-schema';

const Count = Schema.Int.check(Schema.isGreaterThanOrEqualTo(0));

const ModelAnswerStatusSchema = bindingSchema<ModelAnswerStatus>()(
  Schema.Literals(['none', 'preparing', 'ready', 'failed']),
);

export const ModelAnswerViewSchema = bindingSchema<ModelAnswerView>()(
  Schema.Struct({
    status: ModelAnswerStatusSchema,
    question: Schema.NullOr(Schema.String),
    sentences: Schema.Array(Schema.String),
    phrases_in_it: Schema.Array(Schema.String),
    failure: Schema.NullOr(Schema.String),
    shadowed: Count,
  }),
);

const ShadowWordSchema = bindingSchema<ShadowWord>()(
  Schema.Struct({ text: Schema.String, heard: Schema.Boolean }),
);

export const ShadowTakeSchema = bindingSchema<ShadowTake>()(
  Schema.Struct({ words: Schema.Array(ShadowWordSchema), heard: Count, total: Count }),
);
