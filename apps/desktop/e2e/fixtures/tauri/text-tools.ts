import type { Page } from '@playwright/test';

type Mark = 'kept' | 'wrong' | 'missing';

declare global {
  interface Window {
    __ET_TEXT__: {
      normal(text: string): string[];
      same(left: string, right: string): boolean;
      diff(typed: string, keep: string): { text: string; mark: Mark }[];
      flagged(said: string, corrected: string): { text: string; flagged: boolean }[];
    };
  }
}

export async function installTextTools(page: Page): Promise<void> {
  await page.addInitScript(() => {
    function normal(text: string): string[] {
      return text
        .toLowerCase()
        .replace(/[^a-z0-9\s']/g, '')
        .split(/\s+/)
        .filter(Boolean);
    }
    function same(left: string, right: string): boolean {
      return normal(left).join(' ') === normal(right).join(' ');
    }
    function lengthsOf(before: string[], after: string[]): number[][] {
      const lengths = Array.from({ length: before.length + 1 }, () =>
        new Array<number>(after.length + 1).fill(0),
      );
      for (let i = before.length - 1; i >= 0; i -= 1) {
        for (let j = after.length - 1; j >= 0; j -= 1) {
          lengths[i][j] = same(before[i], after[j])
            ? lengths[i + 1][j + 1] + 1
            : Math.max(lengths[i + 1][j], lengths[i][j + 1]);
        }
      }
      return lengths;
    }
    function markAt(before: string[], after: string[], at: number[], lengths: number[][]): Mark {
      const [i, j] = at;
      if (i < before.length && j < after.length && same(before[i], after[j])) return 'kept';
      if (j === after.length) return 'wrong';
      if (i === before.length) return 'missing';
      return lengths[i + 1][j] >= lengths[i][j + 1] ? 'wrong' : 'missing';
    }
    const STEPS = { kept: [1, 1], wrong: [1, 0], missing: [0, 1] } as const;
    function diff(typed: string, keep: string) {
      const before = typed.split(/\s+/).filter(Boolean);
      const after = keep.split(/\s+/).filter(Boolean);
      const lengths = lengthsOf(before, after);
      const words: { text: string; mark: Mark }[] = [];
      let i = 0;
      let j = 0;
      while (i < before.length || j < after.length) {
        const mark = markAt(before, after, [i, j], lengths);
        words.push({ text: mark === 'missing' ? after[j] : before[i], mark });
        i += STEPS[mark][0];
        j += STEPS[mark][1];
      }
      return words;
    }
    function flagged(said: string, corrected: string) {
      const kept = normal(corrected);
      return said
        .split(/\s+/)
        .map((text) => ({ text, flagged: !kept.includes(normal(text).join(' ')) }));
    }
    window.__ET_TEXT__ = { normal, same, diff, flagged };
  });
}
