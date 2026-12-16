import { describe, expect, it } from 'bun:test';
import { cancelsAnswer } from '.';

const escapeKey = { key: 'Escape', isRepeat: false, isComposing: false, hasModifier: false };

describe('cancelsAnswer', () => {
  it('cancels while the answer is recorded or transcribed', () => {
    expect(cancelsAnswer(escapeKey, 'requesting')).toBe(true);
    expect(cancelsAnswer(escapeKey, 'recording')).toBe(true);
    expect(cancelsAnswer(escapeKey, 'transcribing')).toBe(true);
  });

  it('leaves an answer that is already being checked or not started', () => {
    expect(cancelsAnswer(escapeKey, 'saving')).toBe(false);
    expect(cancelsAnswer(escapeKey, 'idle')).toBe(false);
    expect(cancelsAnswer(escapeKey, 'busy')).toBe(false);
  });

  it('ignores other keys, repeats, composition and modifiers', () => {
    expect(cancelsAnswer({ ...escapeKey, key: 'Enter' }, 'recording')).toBe(false);
    expect(cancelsAnswer({ ...escapeKey, isRepeat: true }, 'recording')).toBe(false);
    expect(cancelsAnswer({ ...escapeKey, isComposing: true }, 'recording')).toBe(false);
    expect(cancelsAnswer({ ...escapeKey, hasModifier: true }, 'recording')).toBe(false);
  });
});
