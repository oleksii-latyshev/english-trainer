import { expect, it } from 'bun:test';
import { leavingClass } from './index';

it('always carries the transition so that leaving animates instead of jumping', () => {
  expect(leavingClass(false)).toContain('duration-350');
  expect(leavingClass(true)).toContain('duration-350');
});

it('fades and moves down only while leaving, and only fades under reduced motion', () => {
  expect(leavingClass(false)).not.toContain('opacity-0');
  expect(leavingClass(true)).toContain('opacity-0');
  expect(leavingClass(true)).toContain('motion-reduce:translate-y-0');
});
