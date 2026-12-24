import { describe, expect, it } from 'bun:test';
import { elapsedTalkMs, talkClock } from './index';

describe('talkClock', () => {
  it('shows minutes and seconds against the goal', () => {
    expect(talkClock(72_000, 120)).toEqual({ label: '1:12 of 2:00', isPastGoal: false });
    expect(talkClock(0, 120).label).toBe('0:00 of 2:00');
  });

  it('marks the goal as reached at and after it', () => {
    expect(talkClock(120_000, 120).isPastGoal).toBe(true);
    expect(talkClock(121_900, 120).label).toBe('2:01 of 2:00');
  });

  it('shows only the time when there is no goal', () => {
    expect(talkClock(65_000, null)).toEqual({ label: '1:05', isPastGoal: false });
  });
});

describe('elapsedTalkMs', () => {
  it('adds the time since the snapshot only while the clock runs', () => {
    expect(elapsedTalkMs(9000, 1000, true, 4000)).toBe(12_000);
    expect(elapsedTalkMs(9000, 1000, false, 4000)).toBe(9000);
    expect(elapsedTalkMs(9000, 5000, true, 4000)).toBe(9000);
  });
});
