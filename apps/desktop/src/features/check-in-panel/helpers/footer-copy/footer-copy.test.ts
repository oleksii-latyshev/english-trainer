import { expect, it } from 'bun:test';
import { footerActionLabel, footerCopy } from './index';

it('says prompts are on and offers Busy', () => {
  const copy = footerCopy({ kind: 'on' });
  expect(copy).toEqual({
    line: 'Prompts on · next one at a break',
    action: 'busy',
    isNotice: false,
  });
  expect(footerActionLabel('busy')).toBe('Busy 1 h');
});

it('names when Busy ends and offers Resume', () => {
  const until = new Date(2026, 11, 6, 16, 10).getTime();
  expect(footerCopy({ kind: 'busy', until_ms: until })).toEqual({
    line: 'Quiet until 16:10 (Busy)',
    action: 'resume',
    isNotice: false,
  });
  expect(footerActionLabel('resume')).toBe('Resume');
});

it('explains Focus as a calm notice without a button', () => {
  expect(footerCopy({ kind: 'focus' })).toEqual({
    line: 'Focus is on, so prompts wait. Everything here still works.',
    action: null,
    isNotice: true,
  });
});

it('says why prompts are held and when they return, without a button', () => {
  expect(footerCopy({ kind: 'quiet_hours', until_minute: 8 * 60 + 5 })).toEqual({
    line: 'Quiet hours · prompts return at 08:05',
    action: null,
    isNotice: false,
  });
  expect(footerCopy({ kind: 'done_for_today' }).line).toBe(
    'Done for today · prompts return tomorrow',
  );
  expect(footerCopy({ kind: 'weekend' }).action).toBeNull();
});

it('links to settings when prompts are off', () => {
  expect(footerCopy({ kind: 'off' })).toEqual({
    line: 'Prompts are off',
    action: 'settings',
    isNotice: false,
  });
});
