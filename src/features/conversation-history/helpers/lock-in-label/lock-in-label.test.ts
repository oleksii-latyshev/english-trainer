import { expect, it } from 'bun:test';
import { lockInLabel } from './index';

it('says how many mistakes from which day are open and how long locking them in takes', () => {
  expect(lockInLabel(3, 'yesterday', 3)).toBe(
    '3 mistakes from yesterday are not locked in yet · 3 min',
  );
});

it('uses the singular for one mistake', () => {
  expect(lockInLabel(1, 'today', 2)).toBe('1 mistake from today is not locked in yet · 2 min');
});
