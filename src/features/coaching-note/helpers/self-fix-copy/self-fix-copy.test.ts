import { expect, it } from 'bun:test';
import { stepGainLine } from './index';

it('says where a first-try fix moved the mistake on the ladder', () => {
  expect(stepGainLine(2)).toBe('Counts as a stronger pass · moves to step 2 of 4 in Mistakes');
});
