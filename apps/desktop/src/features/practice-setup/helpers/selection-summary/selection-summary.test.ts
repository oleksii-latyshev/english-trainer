import { expect, it } from 'bun:test';
import { DEFAULT_SELECTION } from '../../constants';
import { selectionSummary } from './index';

it('lists how, topic and length', () => {
  expect(selectionSummary(DEFAULT_SELECTION)).toBe('Speak · Work & technology · 10 min');
  expect(
    selectionSummary({ ...DEFAULT_SELECTION, mode: 'write_then_speak', topic: 'daily_life' }),
  ).toBe('Write, then speak · Daily life · 10 min');
});

it('says No limit without a goal', () => {
  expect(selectionSummary({ ...DEFAULT_SELECTION, duration: null })).toBe(
    'Speak · Work & technology · No limit',
  );
});

it('names a free topic by its subject once there is one', () => {
  const free = { ...DEFAULT_SELECTION, topic: 'free_topic' } as const;
  expect(selectionSummary(free)).toBe('Speak · Free topic · 10 min');
  expect(selectionSummary({ ...free, customTopic: ' a book ' })).toBe('Speak · a book · 10 min');
});
