import { expect, it } from 'bun:test';
import type { LockInView } from '@/core/mistakes';
import {
  allRoundsLine,
  cardKey,
  instruction,
  RETRY_INSTRUCTION,
  roundLine,
  roundName,
  roundNames,
  stepLine,
} from './index';

const VIEW: LockInView = {
  lock_in_id: 3,
  session_id: 9,
  finished: false,
  has_fix_round: false,
  round: 1,
  position: 2,
  round_total: 3,
  card: null,
  summary: null,
};

it('names the rounds, with Fix it first only when the lock-in has it', () => {
  expect([1, 2, 3, 4].map(roundName)).toEqual(['Choose', 'Fill the gap', 'Write it', 'Say it']);
  expect(roundName(0)).toBe('Fix it');
  expect(roundName(9)).toBe('Say it');
  expect(roundNames(false)).toEqual(['Choose', 'Fill the gap', 'Write it', 'Say it']);
  expect(roundNames(true)).toEqual(['Fix it', 'Choose', 'Fill the gap', 'Write it', 'Say it']);
});

it('shows the round and the place in it', () => {
  expect(roundLine(VIEW)).toBe('Choose · round 1 of 4 · 2 of 3');
  expect(roundLine({ ...VIEW, round: 3, position: 4, round_total: 4 })).toBe(
    'Write it · round 3 of 4 · 4 of 4',
  );
});

it('counts the fix round as the first of five', () => {
  expect(roundLine({ ...VIEW, has_fix_round: true, round: 0, position: 1, round_total: 3 })).toBe(
    'Fix it · round 1 of 5 · 1 of 3',
  );
  expect(roundLine({ ...VIEW, has_fix_round: true, round: 1 })).toBe(
    'Choose · round 2 of 5 · 2 of 3',
  );
});

it('gives a retry its own practice-only instruction', () => {
  expect(instruction(2, false)).toBe('Type the missing words.');
  expect(instruction(2, true)).toBe(RETRY_INSTRUCTION);
  expect(instruction(0, false)).toBe('Change the marked part. Type it or say it.');
  expect(RETRY_INSTRUCTION).toBe('Once more. Practice only, it does not change your schedule.');
});

it('says where the mistake moved on the ladder', () => {
  expect(stepLine(3)).toBe('Moves to step 3 of 4 in Mistakes · back tomorrow');
});

it('keys a card by lock-in, round, mistake and try so drafts never clash', () => {
  expect(cardKey(3, 2, 7, false)).toBe('lock-in:3:2:7:1');
  expect(cardKey(3, 2, 7, true)).toBe('lock-in:3:2:7:2');
});

it('says how many rounds were done', () => {
  expect(allRoundsLine(false)).toBe('All four rounds');
  expect(allRoundsLine(true)).toBe('All five rounds');
});
