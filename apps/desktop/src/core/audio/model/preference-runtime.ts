import { KeyValueStore } from 'effect/persistence';
import { Atom } from 'effect/reactivity';
import { legacyDeviceStorage } from '../helpers/preferred-device';

const currentLocalStorage = {
  getItem: (key: string) => window.localStorage.getItem(key),
  setItem: (key: string, value: string) => window.localStorage.setItem(key, value),
  removeItem: (key: string) => window.localStorage.removeItem(key),
};

export const preferenceRuntime = Atom.runtime(
  KeyValueStore.layerStorage(() => legacyDeviceStorage(currentLocalStorage)),
);
