const SYMBOLS: Record<string, string> = {
  Control: '⌃',
  Alt: '⌥',
  Shift: '⇧',
  Super: '⌘',
  Space: 'Space',
};

type KeyPress = Pick<KeyboardEvent, 'code' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey'>;

export function shortcutLabel(shortcut: string): string {
  return shortcut
    .split('+')
    .map((part) => SYMBOLS[part] ?? part)
    .join('');
}

function pressedKey(code: string): string | undefined {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit\d$/.test(code)) return code.slice(5);
  if (code === 'Space') return 'Space';
  return undefined;
}

export function shortcutFromKeys(press: KeyPress): string | undefined {
  const key = pressedKey(press.code);
  if (key === undefined || !(press.ctrlKey || press.altKey || press.metaKey)) return undefined;
  const modifiers = [
    press.ctrlKey && 'Control',
    press.altKey && 'Alt',
    press.shiftKey && 'Shift',
    press.metaKey && 'Super',
  ].filter((modifier) => modifier !== false);
  return [...modifiers, key].join('+');
}
