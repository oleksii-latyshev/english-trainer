import { describe, expect, it } from 'bun:test';
import { minutesToTime, timeToMinutes } from './index';

describe('minutesToTime', () => {
  it('writes minutes after midnight as HH:MM', () => {
    expect(minutesToTime(0)).toBe('00:00');
    expect(minutesToTime(19 * 60)).toBe('19:00');
    expect(minutesToTime(8 * 60 + 5)).toBe('08:05');
    expect(minutesToTime(1439)).toBe('23:59');
  });
});

describe('timeToMinutes', () => {
  it('reads HH:MM back', () => {
    expect(timeToMinutes('00:00')).toBe(0);
    expect(timeToMinutes('08:05')).toBe(485);
    expect(timeToMinutes('23:59')).toBe(1439);
  });

  it('refuses anything that is not a time of day', () => {
    expect(timeToMinutes('')).toBeUndefined();
    expect(timeToMinutes('24:00')).toBeUndefined();
    expect(timeToMinutes('10:75')).toBeUndefined();
    expect(timeToMinutes('7:30')).toBeUndefined();
  });

  it('round-trips every minute of the day', () => {
    for (let minute = 0; minute < 1440; minute += 1) {
      expect(timeToMinutes(minutesToTime(minute))).toBe(minute);
    }
  });
});
