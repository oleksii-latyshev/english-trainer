import { expect, it } from 'bun:test';
import { isTranslatablePath } from './index';

it('allows translation on the Lock it in run and the Mistakes pages', () => {
  expect(isTranslatablePath('/lock-in/12')).toBe(true);
  expect(isTranslatablePath('/mistakes/practice/3')).toBe(true);
  expect(isTranslatablePath('/summary')).toBe(true);
});

it('keeps it off pages with no learnable text', () => {
  expect(isTranslatablePath('/settings')).toBe(false);
  expect(isTranslatablePath('/lock-in')).toBe(false);
});
