import { expect, it } from 'bun:test';
import { FIRST_RUN_PATH } from '@/core/first-run';
import { isTranslatablePath } from './index';

it('allows translation on every learning screen, including one added later', () => {
  expect(isTranslatablePath('/lesson')).toBe(true);
  expect(isTranslatablePath('/lock-in/12')).toBe(true);
  expect(isTranslatablePath('/mistakes/practice/3')).toBe(true);
  expect(isTranslatablePath('/progress')).toBe(true);
  expect(isTranslatablePath('/a-new-learning-screen')).toBe(true);
});

it('keeps it off Settings and the first run', () => {
  expect(isTranslatablePath('/settings')).toBe(false);
  expect(isTranslatablePath('/settings/eva')).toBe(false);
  expect(isTranslatablePath(FIRST_RUN_PATH)).toBe(false);
});
