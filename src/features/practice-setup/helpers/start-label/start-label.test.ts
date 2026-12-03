import { expect, it } from 'bun:test';
import { startLabel } from './index';

it('names the first step of each practice mode', () => {
  expect(startLabel('voice', 'ready')).toBe('Talk to Eva');
  expect(startLabel('text_chat', 'ready')).toBe('Chat with Eva');
  expect(startLabel('write_then_speak', 'ready')).toBe('Write to Eva');
});

it('says what is happening while restoring or starting', () => {
  expect(startLabel('voice', 'restoring')).toBe('Restoring…');
  expect(startLabel('text_chat', 'starting')).toBe('Starting…');
});
