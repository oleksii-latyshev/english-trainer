import type { Page } from '@playwright/test';
import { LOCK_IN_SESSION_ID, type LockInItemSeed, lockInItems } from '../../data/lock-in';

type LockInSeed = { items: LockInItemSeed[]; sessionId: number; spoken: string | null };

export class LockInBackend {
  private items: LockInItemSeed[] = [];
  private spoken: string | null = null;

  constructor(private readonly page: Page) {}

  offering(items: LockInItemSeed[] = lockInItems): this {
    this.items = items;
    return this;
  }

  hearing(spoken: string): this {
    this.spoken = spoken;
    return this;
  }

  async install(): Promise<void> {
    const seed: LockInSeed = {
      items: this.items,
      sessionId: LOCK_IN_SESSION_ID,
      spoken: this.spoken,
    };
    await this.page.addInitScript((state: LockInSeed) => {
      type Attempt = { round: number; mistake_id: number; try_number: number; passed: boolean };
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      const attempts: Attempt[] = [];
      let finished = false;
      let sessionId = state.sessionId;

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
      function gapWords(item: LockInSeed['items'][number]): string {
        const words = item.corrected.split(/\s+/);
        return item.gaps.flatMap((gap) => words.slice(gap.start, gap.end)).join(' ');
      }
      function matches(round: number, item: LockInSeed['items'][number], text: string): boolean {
        if (round === 1) return same(item.corrected, text);
        if (round === 2) return same(item.corrected, text) || same(gapWords(item), text);
        if (round === 3) {
          return same(item.corrected, text) || item.accepted.some((kept) => same(kept, text));
        }
        return normal(text).join(' ').includes(normal(item.corrected).join(' '));
      }
      function find(round: number, id: number, tryNumber: number) {
        return attempts.find(
          (entry) =>
            entry.round === round && entry.mistake_id === id && entry.try_number === tryNumber,
        );
      }
      function nextCard() {
        for (let round = 1; round <= 4; round += 1) {
          const first = state.items.find((item) => !find(round, item.mistake_id, 1));
          if (first) return { round, item: first, tryNumber: 1 };
          const again = state.items.find((item) => {
            const one = find(round, item.mistake_id, 1);
            return one && !one.passed && !find(round, item.mistake_id, 2);
          });
          if (again) return { round, item: again, tryNumber: 2 };
        }
        return null;
      }
      function firstTry(item: LockInSeed['items'][number]): boolean[] {
        return [1, 2, 3, 4].map((round) => Boolean(find(round, item.mistake_id, 1)?.passed));
      }
      function ladderStep(item: LockInSeed['items'][number]): number {
        const passes = firstTry(item).slice(1);
        const stop = passes.indexOf(false);
        return 1 + (stop === -1 ? passes.length : stop);
      }
      function view() {
        const card = nextCard();
        const round = card ? card.round : 4;
        const inRound = attempts.filter((entry) => entry.round === round);
        const missed = inRound.filter((entry) => entry.try_number === 1 && !entry.passed).length;
        const done = card === null;
        return {
          lock_in_id: 5,
          session_id: sessionId,
          finished: done,
          round,
          position: inRound.length + 1,
          round_total: state.items.length + missed,
          card: card
            ? {
                mistake_id: card.item.mistake_id,
                round: card.round,
                is_retry: card.tryNumber === 2,
                question: card.item.question,
                said: card.item.said,
                context: card.item.context,
                options:
                  card.round === 1
                    ? card.item.mistake_id % 2 === 0
                      ? [card.item.corrected, card.item.said]
                      : [card.item.said, card.item.corrected]
                    : [],
                sentence:
                  card.round === 2
                    ? {
                        words: card.item.corrected
                          .split(/\s+/)
                          .map((word, at) =>
                            card.item.gaps.some((gap) => gap.start <= at && at < gap.end)
                              ? null
                              : word,
                          ),
                        gaps: card.item.gaps,
                      }
                    : null,
              }
            : null,
          summary: done
            ? state.items.map((item) => ({
                mistake_id: item.mistake_id,
                said: item.said,
                corrected: item.corrected,
                first_try: firstTry(item),
                step: ladderStep(item),
              }))
            : null,
        };
      }
      function offer() {
        const sheets: Record<string, unknown>[] = [];
        for (const item of state.items) {
          const found = sheets.find((sheet) => sheet.rule_key === item.rule_key) as
            | { lines: unknown[] }
            | undefined;
          const line = {
            said: item.said,
            corrected: item.corrected,
            explanation: item.explanation,
            contrast: item.contrast,
            calque: null,
          };
          if (found) found.lines.push(line);
          else {
            sheets.push({
              rule_key: item.rule_key,
              title: item.rule_title,
              summary: item.rule_summary,
              lines: [line],
            });
          }
        }
        const card = nextCard();
        return {
          session_id: sessionId,
          phase: finished ? 'done' : attempts.length > 0 ? 'in_progress' : 'not_started',
          round: finished || attempts.length === 0 || !card ? null : card.round,
          minutes: state.items.length,
          mistakes: state.items.map((item) => ({
            mistake_id: item.mistake_id,
            rule_title: item.rule_title,
            said: item.said,
            corrected: item.corrected,
          })),
          sheets,
        };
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
      function markAt(before: string[], after: string[], at: number[], lengths: number[][]) {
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
        const words: { text: string; mark: 'kept' | 'wrong' | 'missing' }[] = [];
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
      function answer(text: string) {
        const card = nextCard();
        if (!card) throw { code: 'invalid_request', message: 'This lock-in is finished.' };
        const passed = matches(card.round, card.item, text);
        attempts.push({
          round: card.round,
          mistake_id: card.item.mistake_id,
          try_number: card.tryNumber,
          passed,
        });
        if (nextCard() === null) finished = true;
        let note = passed ? 'Right.' : 'Not quite — here is the version to keep.';
        if (card.tryNumber === 2) {
          note = passed ? 'That matches the version to keep.' : 'Still not the version to keep.';
        }
        window.__ET_MISTAKES__?.emit();
        return {
          result: {
            passed,
            is_retry: card.tryNumber === 2,
            note,
            keep: card.item.corrected,
            typed: card.round === 3 && !passed ? diff(text, card.item.corrected) : null,
            explanation: card.item.explanation,
            contrast: card.item.contrast,
            calque: null,
            retry_queued: card.tryNumber === 1 && !passed,
          },
          view: view(),
        };
      }
      const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
        get_lock_in: (args) => {
          sessionId = Number(args.sessionId);
          return state.items.length === 0 ? null : offer();
        },
        start_lock_in: (args) => {
          sessionId = Number(args.sessionId);
          return view();
        },
        answer_lock_in: (args) => answer(String(args.answer)),
        transcribe_audio: () => ({
          text: state.spoken ?? nextCard()?.item.corrected ?? '',
          language: 'en',
          duration_ms: 2000,
        }),
      };
      if (state.items.length === 0) delete handlers.transcribe_audio;
      internals.invoke = async (command, args = {}) => {
        const handler = handlers[command];
        if (!handler) return originalInvoke(command, args);
        harness.calls.push({ command, args });
        return handler(args);
      };
    }, seed);
  }
}
