import { Schema } from 'effect';
import type { Dimension } from '../bindings/Dimension';
import type { DimensionNote } from '../bindings/DimensionNote';
import type { SpokenPartCheck } from '../bindings/SpokenPartCheck';
import type { SpokenWord } from '../bindings/SpokenWord';
import type { WorkFeedback } from '../bindings/WorkFeedback';
import type { WorkFix } from '../bindings/WorkFix';
import type { WorkKind } from '../bindings/WorkKind';
import type { WorkSituation } from '../bindings/WorkSituation';
import { bindingSchema } from './binding-schema';
import { DiffWordSchema } from './mistakes';

const WorkKindSchema = bindingSchema<WorkKind>()(
  Schema.Literals(['slack_reply', 'pr_review', 'incident_update', 'client_email', 'standup']),
);

export const WorkSituationSchema = bindingSchema<WorkSituation>()(
  Schema.Struct({
    kind: WorkKindSchema,
    from: Schema.String,
    message: Schema.String,
    context: Schema.String,
    ask: Schema.String,
  }),
);

const DimensionSchema = bindingSchema<Dimension>()(
  Schema.Literals(['correctness', 'tone', 'concision', 'phrasing']),
);

const DimensionNoteSchema = bindingSchema<DimensionNote>()(
  Schema.Struct({ dimension: DimensionSchema, ok: Schema.Boolean, note: Schema.String }),
);

const WorkFixSchema = bindingSchema<WorkFix>()(
  Schema.Struct({ original: Schema.String, better: Schema.String, why: Schema.String }),
);

export const WorkFeedbackSchema = bindingSchema<WorkFeedback>()(
  Schema.Struct({
    improved: Schema.String,
    dimensions: Schema.Array(DimensionNoteSchema),
    fixes: Schema.Array(WorkFixSchema),
    diff: Schema.Array(DiffWordSchema),
    parts: Schema.Array(Schema.String),
  }),
);

const SpokenWordSchema = bindingSchema<SpokenWord>()(
  Schema.Struct({ text: Schema.String, said: Schema.Boolean }),
);

export const SpokenPartCheckSchema = bindingSchema<SpokenPartCheck>()(
  Schema.Struct({ words: Schema.Array(SpokenWordSchema), all_said: Schema.Boolean }),
);
