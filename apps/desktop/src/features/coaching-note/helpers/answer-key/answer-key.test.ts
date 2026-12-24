import { expect, it } from 'bun:test';
import { answerKey, targetOfKey } from './index';

it('turns a key back into the answer it names', () => {
  const target = { sessionId: 12, sequence: 3 };
  expect(targetOfKey(answerKey(target))).toEqual(target);
});
