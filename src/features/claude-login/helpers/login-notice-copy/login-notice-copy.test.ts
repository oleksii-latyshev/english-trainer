import { expect, it } from 'bun:test';
import type { ClaudeLogin } from '@/core/ipc';
import { INSTALL_COMMAND, loginNoticeCopy, SIGN_IN_COMMAND } from '.';

const login = (state: ClaudeLogin['state'], days_left: number | null = null): ClaudeLogin => ({
  state,
  days_left,
});

it('stays silent while the sign-in works or cannot be read', () => {
  expect(loginNoticeCopy(login('signed_in', 20))).toBeNull();
  expect(loginNoticeCopy(login('unknown'))).toBeNull();
});

it('tells a signed-out learner what to run and that talking still works', () => {
  const copy = loginNoticeCopy(login('signed_out'));
  expect(copy?.tone).toBe('warn');
  expect(copy?.commands).toEqual([SIGN_IN_COMMAND]);
  expect(copy?.message).toContain('Talking still works');
  expect(loginNoticeCopy(login('expired'))?.commands).toEqual([SIGN_IN_COMMAND]);
});

it('asks for the install before the sign-in when Claude Code is missing', () => {
  expect(loginNoticeCopy(login('not_installed'))?.commands).toEqual([
    INSTALL_COMMAND,
    SIGN_IN_COMMAND,
  ]);
});

it('says how many days are left in a plain tone', () => {
  expect(loginNoticeCopy(login('expires_soon', 2))?.message).toBe(
    'Your Claude Code sign-in ends in 2 days.',
  );
  expect(loginNoticeCopy(login('expires_soon', 1))?.message).toContain('in 1 day.');
  expect(loginNoticeCopy(login('expires_soon', 2))?.tone).toBe('plain');
});
