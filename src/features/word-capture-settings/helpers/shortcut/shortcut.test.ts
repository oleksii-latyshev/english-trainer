import { expect, it } from 'bun:test';
import { shortcutFromKeys, shortcutLabel } from '.';

const none = { ctrlKey: false, altKey: false, shiftKey: false, metaKey: false };

it('shows a shortcut with the Mac key symbols', () => {
  expect(shortcutLabel('Control+Alt+E')).toBe('⌃⌥E');
  expect(shortcutLabel('Shift+Super+Space')).toBe('⇧⌘Space');
});

it('records a modifier and one letter, digit or Space', () => {
  expect(shortcutFromKeys({ ...none, ctrlKey: true, altKey: true, code: 'KeyD' })).toBe(
    'Control+Alt+D',
  );
  expect(shortcutFromKeys({ ...none, metaKey: true, shiftKey: true, code: 'Digit7' })).toBe(
    'Shift+Super+7',
  );
  expect(shortcutFromKeys({ ...none, altKey: true, code: 'Space' })).toBe('Alt+Space');
});

it('ignores a bare key, Shift alone and other keys', () => {
  expect(shortcutFromKeys({ ...none, code: 'KeyE' })).toBeUndefined();
  expect(shortcutFromKeys({ ...none, shiftKey: true, code: 'KeyE' })).toBeUndefined();
  expect(shortcutFromKeys({ ...none, ctrlKey: true, code: 'F5' })).toBeUndefined();
  expect(shortcutFromKeys({ ...none, ctrlKey: true, code: 'ControlLeft' })).toBeUndefined();
});
