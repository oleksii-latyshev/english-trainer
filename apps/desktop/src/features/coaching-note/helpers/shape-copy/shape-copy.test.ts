import { describe, expect, it } from 'bun:test';
import { chipLabel, partLabel } from '.';

describe('chipLabel', () => {
  it('ticks a part that is there', () => {
    expect(chipLabel('point', 'present')).toBe('✓ Point');
  });

  it('says a weak part is buried', () => {
    expect(chipLabel('reason', 'weak')).toBe('Reason buried');
  });

  it('names a missing part', () => {
    expect(chipLabel('wrap_up', 'missing')).toBe('No wrap-up');
    expect(chipLabel('example', 'missing')).toBe('No example');
  });
});

describe('partLabel', () => {
  it('writes the wrap-up with a hyphen', () => {
    expect(partLabel('wrap_up')).toBe('Wrap-up');
  });
});
