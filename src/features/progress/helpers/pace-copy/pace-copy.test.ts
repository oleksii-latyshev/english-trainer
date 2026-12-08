import { expect, it } from 'bun:test';
import { paceTargetOptions, paceVerdict } from '.';

const pace = { per_week: [], conversations: [], recent: 87, target: 120, is_below_target: true };

it('says how far the recent pace is under the target', () => {
  expect(paceVerdict(pace)).toBe('33 words per minute under your target');
});

it('says the target is met and waits for a first spoken conversation', () => {
  expect(paceVerdict({ ...pace, recent: 126, is_below_target: false })).toBe(
    'At your target. Keep talking.',
  );
  expect(paceVerdict({ ...pace, recent: null, is_below_target: false })).toBe(
    'Your pace shows after a spoken conversation.',
  );
});

it('keeps a saved target that is not one of the usual choices', () => {
  expect(paceTargetOptions(120).map((option) => option.value)).toEqual([100, 120, 140, 160]);
  expect(paceTargetOptions(130).map((option) => option.value)).toEqual([100, 120, 130, 140, 160]);
});
