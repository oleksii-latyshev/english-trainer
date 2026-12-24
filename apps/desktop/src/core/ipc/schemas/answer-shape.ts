import { Schema } from 'effect';
import type { AnswerShape } from '../bindings/AnswerShape';
import type { ShapeLine } from '../bindings/ShapeLine';
import type { ShapeRating } from '../bindings/ShapeRating';
import { bindingSchema } from './binding-schema';

const PartKind = Schema.Literals(['point', 'reason', 'example', 'wrap_up']);

const ShapeRatingSchema = bindingSchema<ShapeRating>()(
  Schema.Struct({ part: PartKind, status: Schema.Literals(['present', 'weak', 'missing']) }),
);

const ShapeLineSchema = bindingSchema<ShapeLine>()(
  Schema.Struct({ part: PartKind, text: Schema.String }),
);

export const AnswerShapeSchema = bindingSchema<AnswerShape>()(
  Schema.Struct({
    sequence: Schema.Int,
    question: Schema.String,
    answer: Schema.String,
    ratings: Schema.Array(ShapeRatingSchema),
    summary: Schema.String,
    reshaped: Schema.Array(ShapeLineSchema),
  }),
);
