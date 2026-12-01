import { expect, it } from 'bun:test';
import type { LockInView } from '@/core/mistakes';
import { cardKey, instruction, RETRY_INSTRUCTION, roundLine, roundName, stepLine } from './index';

const VIEW: LockInView = {
  lock_in_id: 3,
  session_id: 9,
  finished: false,
  round: 1,
  position: 2,
  round_total: 3,
  card: null,
  summary: null,
};

it('names the four rounds and clamps an unknown one', () => {
  expect([1, 2, 3, 4].map(roundName)).toEqual(['Choose', 'Fill the gap', 'Write it', 'Say it']);
  expect(roundName(0)).toBe('Choose');
  expect(roundName(9)).toBe('Say it');
});

it('shows the round and the place in it', () => {
  expect(roundLine(VIEW)).toBe('Choose · round 1 of 4 · 2 of 3');
  expect(roundLine({ ...VIEW, round: 3, position: 4, round_total: 4 })).toBe(
    'Write it · round 3 of 4 · 4 of 4',
  );
});

it('gives a retry its own practice-only instruction', () => {
  expect(instruction(2, false)).toBe('Type the missing words.');
  expect(instruction(2, true)).toBe(RETRY_INSTRUCTION);
  expect(RETRY_INSTRUCTION).toBe('Once more. Practice only, it does not change your schedule.');
});

it('says where the mistake moved on the ladder', () => {
  expect(stepLine(3)).toBe('Moves to step 3 of 4 in Mistakes · back tomorrow');
});

it('keys a card by lock-in, round, mistake and try so drafts never clash', () => {
  expect(cardKey(3, 2, 7, false)).toBe('lock-in:3:2:7:1');
  expect(cardKey(3, 2, 7, true)).toBe('lock-in:3:2:7:2');
});
