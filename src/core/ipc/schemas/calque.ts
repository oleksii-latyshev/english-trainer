import { Schema } from 'effect';
import type { CalqueSource } from '../bindings/CalqueSource';
import { bindingSchema } from './binding-schema';

export const CalqueSourceSchema = bindingSchema<CalqueSource>()(
  Schema.Struct({ phrase: Schema.String, language: Schema.String }),
);
