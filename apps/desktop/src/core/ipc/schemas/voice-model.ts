import { Schema } from 'effect';
import type { VoiceModelOffer } from '../bindings/VoiceModelOffer';
import type { VoiceModelProgress } from '../bindings/VoiceModelProgress';
import { bindingSchema } from './binding-schema';

export const VoiceModelOfferSchema = bindingSchema<VoiceModelOffer>()(
  Schema.Struct({ size_bytes: Schema.Number, is_installed: Schema.Boolean }),
);

export const VoiceModelProgressSchema = bindingSchema<VoiceModelProgress>()(
  Schema.Struct({ downloaded_bytes: Schema.Number, total_bytes: Schema.Number }),
);
