import { KeyValueStore } from 'effect/persistence';
import { Atom } from 'effect/reactivity';

export const practiceSelectionRuntime = Atom.runtime(
  KeyValueStore.layerStorage(() => window.localStorage),
);
