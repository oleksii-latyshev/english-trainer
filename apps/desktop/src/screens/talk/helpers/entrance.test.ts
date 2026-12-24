import { expect, it } from 'bun:test';
import { entranceClass } from './entrance';

it('adds nothing once the entrance is over', () => {
  expect(entranceClass(false, 'composer')).toBe('');
});

it('staggers the steps and fades under reduced motion', () => {
  expect(entranceClass(true, 'message')).toContain('[animation-delay:200ms]');
  expect(entranceClass(true, 'composer')).toContain('[animation-delay:550ms]');
  expect(entranceClass(true, 'session')).toContain('motion-reduce:[--drop:0px]');
});
