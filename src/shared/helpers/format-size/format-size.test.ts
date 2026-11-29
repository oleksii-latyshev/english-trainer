import { describe, expect, it } from 'bun:test';
import { formatSize } from './index';

describe('format size', () => {
  it('rounds to whole megabytes and never shows zero', () => {
    expect(formatSize(148 * 1024 * 1024)).toBe('148 MB');
    expect(formatSize(10)).toBe('1 MB');
  });

  it('switches to gigabytes from 1000 MB', () => {
    expect(formatSize(1.5 * 1024 * 1024 * 1024)).toBe('1.5 GB');
  });
});
