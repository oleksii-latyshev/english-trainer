import { expect, it } from 'bun:test';
import { IpcError } from '@/core/ipc';
import { draftAtom, lookupAtom, panelOpenAtom, selectionAtom } from '../model/atoms';
import {
  changeDraft,
  closePanel,
  retryExplanation,
  submitDraft,
  translateSelection,
} from '../model/commands';
import { commands, makeSession, openGate, settle, type } from './session-harness';

it('shows the translation as soon as it arrives and the explanation after it', async () => {
  const { registry, rust } = makeSession();
  const releaseExplanation = openGate(rust.explanationGates, 'take it for granted');

  type(registry, 'take it for granted');
  await settle();

  const lookup = registry.get(lookupAtom);
  expect(lookup.tag === 'translated' && lookup.translation.translation).toBe(
    'Перевод: take it for granted',
  );
  expect(lookup.tag === 'translated' && lookup.explanation.tag).toBe('pending');

  releaseExplanation();
  await settle();
  const explained = registry.get(lookupAtom);
  expect(explained.tag === 'translated' && explained.explanation).toEqual({
    tag: 'ready',
    text: 'Meaning of take it for granted.',
  });
});

it('translates a phrase and sends the normalised text', async () => {
  const { registry, rust } = makeSession();

  type(registry, '  “I have been working here.”  ');
  await settle();

  expect(rust.calls[0]).toEqual({
    command: 'translate_text',
    args: { request: { text: 'I have been working here', context: '' } },
  });
  expect(registry.get(draftAtom)).toBe('I have been working here');
});

it('sends the sentence around a selection as context', async () => {
  const { registry, rust } = makeSession();
  registry.set(selectionAtom, {
    text: 'projects',
    context: 'Which useful tool helps you plan your projects?',
    anchor: { left: 0, top: 0, placement: 'above' },
  });

  translateSelection(registry);
  await settle();

  expect(rust.calls[0]?.args).toEqual({
    request: { text: 'projects', context: 'Which useful tool helps you plan your projects?' },
  });
  expect(registry.get(panelOpenAtom)).toBe(true);
  expect(registry.get(selectionAtom)).toBeUndefined();
});

it('never lets a slow older translation replace a newer selection', async () => {
  const { registry, rust } = makeSession();
  const releaseOlder = openGate(rust.translationGates, 'older phrase');

  type(registry, 'older phrase');
  await settle();
  expect(registry.get(lookupAtom).tag).toBe('translating');

  changeDraft(registry, 'newer phrase');
  submitDraft(registry);
  await settle();
  releaseOlder();
  await settle();

  const lookup = registry.get(lookupAtom);
  expect(lookup.tag === 'translated' && lookup.translation.text).toBe('newer phrase');
});

it('never shows a late explanation for a previous selection', async () => {
  const { registry, rust } = makeSession();
  const releaseOlder = openGate(rust.explanationGates, 'older phrase');

  type(registry, 'older phrase');
  await settle();
  changeDraft(registry, 'newer phrase');
  submitDraft(registry);
  await settle();
  releaseOlder();
  await settle();

  const lookup = registry.get(lookupAtom);
  expect(lookup.tag === 'translated' && lookup.translation.text).toBe('newer phrase');
  expect(lookup.tag === 'translated' && lookup.explanation).toEqual({
    tag: 'ready',
    text: 'Meaning of newer phrase.',
  });
});

it('drops a pending lookup when the panel is closed', async () => {
  const { registry, rust } = makeSession();
  const release = openGate(rust.translationGates, 'useful');

  type(registry, 'useful');
  await settle();
  closePanel(registry);
  release();
  await settle();

  expect(registry.get(lookupAtom)).toEqual({ tag: 'idle' });
  expect(registry.get(panelOpenAtom)).toBe(false);
  expect(commands(rust)).toEqual(['translate_text']);
});

it('keeps the translation when the explanation fails and retries only the explanation', async () => {
  const { registry, rust } = makeSession();
  rust.failingExplanations = 1;

  type(registry, 'useful');
  await settle();
  const failed = registry.get(lookupAtom);
  expect(failed.tag === 'translated' && failed.translation.translation).toBe('Перевод: useful');
  expect(failed.tag === 'translated' && failed.explanation.tag).toBe('failed');

  retryExplanation(registry);
  await settle();

  const retried = registry.get(lookupAtom);
  expect(retried.tag === 'translated' && retried.explanation).toEqual({
    tag: 'ready',
    text: 'Meaning of useful.',
  });
  expect(commands(rust)).toEqual(['translate_text', 'explain_text', 'explain_text']);
});

it('keeps the recovery copy of a failed translation and skips the explanation', async () => {
  const { registry, rust } = makeSession();
  rust.failingTranslations.set(
    'useful',
    new IpcError({ code: 'process_failed', message: 'Translation could not finish. Retry.' }),
  );

  type(registry, 'useful');
  await settle();

  const lookup = registry.get(lookupAtom);
  expect(lookup.tag === 'failed' && lookup.failure).toMatchObject({
    code: 'process_failed',
    message: 'Translation could not finish. Retry.',
  });
  expect(commands(rust)).toEqual(['translate_text']);

  rust.failingTranslations.clear();
  submitDraft(registry);
  await settle();
  expect(registry.get(lookupAtom).tag).toBe('translated');
});

it('rejects text over the phrase limit without calling Rust', async () => {
  const { registry, rust } = makeSession();

  type(registry, 'one two three four five six seven eight nine');
  await settle();

  const lookup = registry.get(lookupAtom);
  expect(lookup.tag === 'failed' && lookup.failure).toMatchObject({ code: 'invalid_request' });
  expect(rust.calls).toEqual([]);
});

it('forgets an earlier result when the typed text changes', async () => {
  const { registry } = makeSession();

  type(registry, 'useful');
  await settle();
  expect(registry.get(lookupAtom).tag).toBe('translated');

  changeDraft(registry, 'usefu');
  expect(registry.get(lookupAtom)).toEqual({ tag: 'idle' });
});
