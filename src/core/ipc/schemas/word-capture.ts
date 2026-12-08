import { Schema } from 'effect';
import type { CaptureAccess } from '../bindings/CaptureAccess';
import type { SavedWord } from '../bindings/SavedWord';
import type { WordCapture } from '../bindings/WordCapture';
import type { WordCaptureOverview } from '../bindings/WordCaptureOverview';
import type { WordCaptureSettings } from '../bindings/WordCaptureSettings';
import { bindingSchema } from './binding-schema';
import { PhraseCardRecordSchema } from './learning';

export const WordCaptureSettingsSchema = bindingSchema<WordCaptureSettings>()(
  Schema.Struct({ enabled: Schema.Boolean, shortcut: Schema.String }),
);

export const WordCaptureOverviewSchema = bindingSchema<WordCaptureOverview>()(
  Schema.Struct({
    settings: WordCaptureSettingsSchema,
    supported: Schema.Boolean,
    access_granted: Schema.Boolean,
  }),
);

const CaptureAccessSchema = bindingSchema<CaptureAccess>()(
  Schema.Literals(['granted', 'needed']),
);

export const WordCaptureSchema = bindingSchema<WordCapture>()(
  Schema.Struct({
    id: Schema.Int,
    text: Schema.String,
    context: Schema.String,
    access: CaptureAccessSchema,
  }),
);

export const SavedWordSchema = bindingSchema<SavedWord>()(
  Schema.Struct({ card: PhraseCardRecordSchema, already_saved: Schema.Boolean }),
);
