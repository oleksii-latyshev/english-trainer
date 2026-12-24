import { Schema } from 'effect';
import type { Platform } from '../bindings/Platform';
import { bindingSchema } from './binding-schema';

export const PlatformSchema = bindingSchema<Platform>()(Schema.Literals(['macos', 'windows']));
