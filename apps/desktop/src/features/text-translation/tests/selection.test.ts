import { expect, it } from 'bun:test';
import { draftAtom, lookupAtom, panelOpenAtom, selectionAtom } from '../model/atoms';
import { selectText } from '../model/commands';
import { makeSession, settle, type } from './session-harness';

it('translates a new finished selection at once while a translation is open', async () => {
  const { registry, rust } = makeSession();
  const anchor = { left: 0, top: 0, placement: 'above' } as const;
  type(registry, 'first');
  await settle();

  selectText(registry, { text: 'second', context: 'the second word', anchor }, false);
  await settle();
  expect(registry.get(draftAtom)).toBe('first');

  selectText(registry, { text: 'second', context: 'the second word', anchor }, true);
  await settle();
  selectText(registry, { text: 'second', context: 'the second word', anchor }, true);
  await settle();

  const lookup = registry.get(lookupAtom);
  expect(lookup.tag === 'translated' && lookup.translation.text).toBe('second');
  expect(registry.get(panelOpenAtom)).toBe(true);
  expect(rust.calls.filter((call) => call.command === 'translate_text')).toHaveLength(2);
});

it('only offers the Translate button for a selection while the panel is closed', () => {
  const { registry, rust } = makeSession();
  const selection = {
    text: 'word',
    context: 'a word',
    anchor: { left: 0, top: 0, placement: 'above' },
  } as const;
  selectText(registry, selection, true);
  expect(registry.get(selectionAtom)).toEqual(selection);
  expect(registry.get(panelOpenAtom)).toBe(false);
  expect(rust.calls).toHaveLength(0);
});
