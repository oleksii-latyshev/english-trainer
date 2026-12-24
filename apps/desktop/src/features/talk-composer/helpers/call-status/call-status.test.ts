import { describe, expect, it } from 'bun:test';
import { describeTurn, type TurnState } from '../turn-state';
import { callStatus, needsPress } from '.';

const FLOW = { isHandsFree: true, endPauseMs: 1500 };
const QUIET = { isWaitingForWord: false, canCutIn: false };
const HANDS_FREE = { autoListen: true, handsFree: true };

function status(state: TurnState, patch: Partial<typeof QUIET> = {}) {
  return callStatus(state, describeTurn(state, FLOW), { ...QUIET, ...patch });
}

describe('call status line', () => {
  it('says that Eva waits while a word is being typed, whatever the turn does', () => {
    expect(status({ tag: 'speaking' }, { isWaitingForWord: true })).toBe(
      'Eva waits while you type',
    );
  });

  it('names mute and Eva speaking in the words of a call', () => {
    expect(status({ tag: 'paused' })).toBe('You are muted');
    expect(status({ tag: 'speaking' })).toBe('Eva is speaking');
    expect(status({ tag: 'speaking' }, { canCutIn: true })).toBe(
      'Eva is speaking. Cut in any time',
    );
  });

  it('keeps the turn wording for every other state', () => {
    expect(status({ tag: 'thinking' })).toBe('Thinking');
    expect(status({ tag: 'auto-listen', isLive: true, isHeld: false })).toBe('Listening…');
  });
});

describe('push to talk in a call', () => {
  it('is always offered when the microphone does not open by itself', () => {
    for (const flow of [
      { autoListen: false, handsFree: true },
      { autoListen: true, handsFree: false },
    ]) {
      expect(needsPress({ tag: 'speaking' }, flow)).toBe(true);
    }
  });

  it('stays out of a hands-free call until the microphone needs a press', () => {
    expect(needsPress({ tag: 'idle' }, HANDS_FREE)).toBe(true);
    expect(needsPress({ tag: 'auto-listen', isLive: true, isHeld: false }, HANDS_FREE)).toBe(false);
    expect(needsPress({ tag: 'speaking' }, HANDS_FREE)).toBe(false);
  });

  it('gives way to Unmute while muted', () => {
    expect(needsPress({ tag: 'paused' }, { autoListen: false, handsFree: false })).toBe(false);
  });
});
