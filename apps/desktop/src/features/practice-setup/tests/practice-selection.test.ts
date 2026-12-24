import { expect, it } from 'bun:test';
import { AtomRegistry } from 'effect/reactivity';
import { installFakeLocalStorage } from '@/shared/testing/fake-local-storage';
import { DEFAULT_SELECTION } from '../constants';

const KEY = 'english_trainer_practice_selection';
const stored = installFakeLocalStorage({
  [KEY]: JSON.stringify({
    mode: 'text_chat',
    topic: 'daily_life',
    interviewFocus: 'job_interview_technical',
    customTopic: '',
    duration: null,
  }),
});

it('remembers the selection from the last visit', async () => {
  const { practiceSelectionAtom } = await import('../model/atoms');
  const registry = AtomRegistry.make();
  expect(registry.get(practiceSelectionAtom)).toEqual({
    mode: 'text_chat',
    topic: 'daily_life',
    interviewFocus: 'job_interview_technical',
    customTopic: '',
    duration: null,
  });
});

it('stores a changed selection', async () => {
  const { practiceSelectionAtom } = await import('../model/atoms');
  const registry = AtomRegistry.make();
  registry.set(practiceSelectionAtom, { ...DEFAULT_SELECTION, duration: 900 });
  expect(JSON.parse(stored.get(KEY) ?? '{}')).toMatchObject({ mode: 'voice', duration: 900 });
});

it('keeps the valid fields and defaults the unusable ones', async () => {
  stored.set(KEY, '{"mode":"voice","topic":"nonsense","duration":42}');
  const { practiceSelectionAtom } = await import('../model/atoms');
  const registry = AtomRegistry.make();
  expect(registry.get(practiceSelectionAtom)).toEqual(DEFAULT_SELECTION);
});
