import { afterAll, describe, expect, it } from 'bun:test';
import { AtomRegistry } from 'effect/reactivity';
import { PREFERRED_MICROPHONE_KEY, parsePreferredDeviceId } from '../helpers/preferred-device';
import { preferredMicrophoneAtom } from '../model/preferred-microphone';

function memoryStorage(stored: string | undefined) {
  const items = new Map<string, string>();
  if (stored !== undefined) items.set(PREFERRED_MICROPHONE_KEY, stored);
  return {
    items,
    getItem: (key: string) => items.get(key) ?? null,
    setItem: (key: string, value: string) => void items.set(key, value),
    removeItem: (key: string) => void items.delete(key),
  };
}

function startAppWith(storage: ReturnType<typeof memoryStorage>) {
  Reflect.set(globalThis, 'window', { localStorage: storage });
  return AtomRegistry.make();
}

function remembered(registry: AtomRegistry.AtomRegistry) {
  return parsePreferredDeviceId(registry.get(preferredMicrophoneAtom));
}

describe('remembered microphone', () => {
  afterAll(() => {
    Reflect.deleteProperty(globalThis, 'window');
  });

  it('reads the plain id earlier versions stored', () => {
    const registry = startAppWith(memoryStorage('usb-microphone-id'));
    expect(remembered(registry)).toBe('usb-microphone-id');
  });

  it('remembers a new choice and reads it back after a restart', () => {
    const storage = memoryStorage(undefined);
    startAppWith(storage).set(preferredMicrophoneAtom, 'airpods-id');
    expect(storage.items.get(PREFERRED_MICROPHONE_KEY)).toBe('"airpods-id"');
    expect(remembered(startAppWith(storage))).toBe('airpods-id');
  });

  it('falls back to the system default when the choice is cleared', () => {
    const storage = memoryStorage('"airpods-id"');
    startAppWith(storage).set(preferredMicrophoneAtom, '');
    expect(remembered(startAppWith(storage))).toBe('');
  });
});
