import { Schema, SchemaGetter } from 'effect';
import { withFallback } from '@/shared/schema/with-fallback';
import {
  DEFAULT_SELECTION,
  INTERVIEW_FOCUS_CHOICES,
  MAX_CUSTOM_TOPIC_CHARS,
  MODE_CHOICES,
  TOPIC_CHOICES,
} from '../../constants';

const SelectionFields = Schema.Struct({
  mode: withFallback(
    Schema.Literals(MODE_CHOICES.map((choice) => choice.id)),
    DEFAULT_SELECTION.mode,
  ),
  topic: withFallback(
    Schema.Literals(TOPIC_CHOICES.map((choice) => choice.id)),
    DEFAULT_SELECTION.topic,
  ),
  interviewFocus: withFallback(
    Schema.Literals(INTERVIEW_FOCUS_CHOICES.map((choice) => choice.value)),
    DEFAULT_SELECTION.interviewFocus,
  ),
  customTopic: withFallback(
    Schema.String.check(Schema.isMaxLength(MAX_CUSTOM_TOPIC_CHARS)),
    DEFAULT_SELECTION.customTopic,
  ),
  duration: withFallback(
    Schema.NullOr(Schema.Literals([300, 600, 900])),
    DEFAULT_SELECTION.duration,
  ),
});

function asFields(value: unknown): (typeof SelectionFields)['Encoded'] {
  const isRecord = typeof value === 'object' && value !== null && !Array.isArray(value);
  return isRecord ? value : {};
}

export const PracticeSelectionSchema = Schema.Unknown.pipe(
  Schema.decodeTo(SelectionFields, {
    decode: SchemaGetter.transform(asFields),
    encode: SchemaGetter.passthrough(),
  }),
);
