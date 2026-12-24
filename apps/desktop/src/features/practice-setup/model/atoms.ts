import { Atom } from 'effect/reactivity';
import { DEFAULT_SELECTION } from '../constants';
import { PracticeSelectionSchema } from '../helpers/selection-schema';
import { practiceSelectionRuntime } from './runtime';

const PRACTICE_SELECTION_KEY = 'english_trainer_practice_selection';

export const practiceSelectionAtom = Atom.kvs({
  runtime: practiceSelectionRuntime,
  key: PRACTICE_SELECTION_KEY,
  schema: PracticeSelectionSchema,
  defaultValue: () => DEFAULT_SELECTION,
  mode: 'sync',
});
