import { expect, it } from 'bun:test';
import { keySourceLabel } from '.';

it('names where the key comes from', () => {
  expect(keySourceLabel('settings', 'this Mac')).toBe('Saved, encrypted on this Mac');
  expect(keySourceLabel('environment', 'this Mac')).toBe(
    'Using the ENG_TRAINER_GEMINI_API_KEY environment variable',
  );
});
