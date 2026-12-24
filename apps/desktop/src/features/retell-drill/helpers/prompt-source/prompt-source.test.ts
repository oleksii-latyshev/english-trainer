import { describe, expect, test } from 'bun:test';
import { promptSourceLabel } from './index';

const NOW = new Date(2026, 10, 25, 12).getTime();
const DAY_MS = 86_400_000;

describe('prompt source label', () => {
  test('a conversation of today or yesterday says so', () => {
    expect(promptSourceLabel({ kind: 'conversation', answered_at: NOW }, NOW)).toBe(
      'From your conversation today',
    );
    expect(promptSourceLabel({ kind: 'conversation', answered_at: NOW - DAY_MS }, NOW)).toBe(
      'From your conversation yesterday',
    );
  });

  test('a conversation within the week names the weekday', () => {
    expect(promptSourceLabel({ kind: 'conversation', answered_at: NOW - 3 * DAY_MS }, NOW)).toBe(
      'From your conversation on Sunday',
    );
  });

  test('an older conversation names the date', () => {
    expect(promptSourceLabel({ kind: 'conversation', answered_at: NOW - 10 * DAY_MS }, NOW)).toBe(
      'From your conversation on Nov 15',
    );
  });

  test('profile and fixed prompts name their source', () => {
    expect(promptSourceLabel({ kind: 'profile' }, NOW)).toBe('From your profile');
    expect(promptSourceLabel({ kind: 'fixed' }, NOW)).toBe("From Eva's list");
  });
});
