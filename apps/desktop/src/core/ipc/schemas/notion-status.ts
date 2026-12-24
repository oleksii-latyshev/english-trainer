import { Schema } from 'effect';
import type { NotionStatus } from '../bindings/NotionStatus';
import { bindingSchema } from './binding-schema';

export const NotionStatusSchema = bindingSchema<NotionStatus>()(
  Schema.Struct({
    connected: Schema.Boolean,
    folder_title: Schema.NullOr(Schema.String),
    workspace_name: Schema.NullOr(Schema.String),
    last_synced_at_ms: Schema.NullOr(Schema.Number),
    last_error: Schema.NullOr(Schema.String),
    is_syncing: Schema.Boolean,
  }),
);
