import { describe, expect, it } from 'bun:test';
import { selfTalkClock } from './index';

describe('selfTalkClock', () => {
  it('counts down the minute in whole seconds', () => {
    expect(selfTalkClock(0)).toEqual({ label: '1:00 left', isOver: false });
    expect(selfTalkClock(17_400)).toEqual({ label: '0:43 left', isOver: false });
    expect(selfTalkClock(59_100)).toEqual({ label: '0:01 left', isOver: false });
  });

  it('is over at the minute and never shows less than nothing', () => {
    expect(selfTalkClock(60_000)).toEqual({ label: '0:00 left', isOver: true });
    expect(selfTalkClock(75_000)).toEqual({ label: '0:00 left', isOver: true });
  });
});
