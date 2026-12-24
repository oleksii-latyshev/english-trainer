import type { Page } from '@playwright/test';
import {
  type FixItemSeed,
  type HeardSeed,
  type LessonPhraseSeed,
  lessonPrompt,
} from '../../data/lesson';
import type { LessonSeed, Pace } from './lesson-seed';

export class LessonBackend {
  private seed: LessonSeed = {
    fixItems: [],
    hasPhrasesStep: false,
    heard: [],
    phrases: [],
    pace: null,
    prompt: lessonPrompt,
  };

  withFixItems(fixItems: readonly FixItemSeed[]): this {
    this.seed = { ...this.seed, fixItems };
    return this;
  }

  hearingAgain(heard: readonly HeardSeed[]): this {
    this.seed = { ...this.seed, heard };
    return this;
  }

  withPhrasesStep(): this {
    this.seed = { ...this.seed, hasPhrasesStep: true };
    return this;
  }

  usingPhrases(phrases: readonly LessonPhraseSeed[]): this {
    this.seed = { ...this.seed, phrases };
    return this;
  }

  pacing(pace: Pace): this {
    this.seed = { ...this.seed, pace };
    return this;
  }

  async install(): Promise<void> {
    await this.page.addInitScript((seed: LessonSeed) => {
      type Step =
        | 'fix_yesterday'
        | 'phrases'
        | 'listen'
        | 'talk'
        | 'debrief'
        | 'lock_in'
        | 'retell'
        | 'write';
      type Length = 'standard' | 'long';
      type Status = 'pending' | 'done' | 'skipped' | 'not_needed';
      type Lesson = {
        length: Length;
        statuses: Partial<Record<Step, Status>>;
        sessionId: number | null;
        retellWordsPerMinute: number | null;
      };
      const STANDARD: Step[] = ['fix_yesterday', 'phrases', 'talk', 'debrief', 'lock_in', 'retell'];
      const LONG: Step[] = [...STANDARD.slice(0, 2), 'listen', ...STANDARD.slice(2), 'write'];
      const orderOf = (of: Lesson): Step[] => (of.length === 'long' ? LONG : STANDARD);
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      let lesson: Lesson | null = null;

      function refuse(message: string): never {
        throw { code: 'invalid_request', message };
      }
      function today(): Lesson {
        if (!lesson) throw { code: 'invalid_session', message: 'No lesson today.' };
        return lesson;
      }
      function current(of: Lesson): Step | 'result' {
        return orderOf(of).find((step) => of.statuses[step] === 'pending') ?? 'result';
      }
      function isBelowTarget(): boolean {
        return seed.pace !== null && seed.pace.recent < seed.pace.target;
      }
      function sayAgain(of: Lesson) {
        if (of.statuses.retell !== 'done' || of.retellWordsPerMinute === null) return null;
        return {
          pace_before: seed.pace?.recent ?? null,
          pace_after: of.retellWordsPerMinute,
          fixes: seed.heard.map((item, index) => ({
            mistake_id: index + 1,
            said: seed.fixItems[index]?.said ?? '',
            corrected: item.corrected,
            heard: item.heard,
          })),
        };
      }
      function phrases(of: Lesson) {
        if (of.sessionId === null) return [];
        const retold = of.statuses.retell === 'done';
        return seed.phrases.map((item) => ({
          phrase: item.phrase,
          meaning: item.meaning,
          in_conversation: item.inConversation,
          in_say_again: retold ? item.inSayAgain : null,
        }));
      }
      function tomorrow(of: Lesson) {
        if (current(of) !== 'result') return [];
        return seed.fixItems.map((item, index) => ({
          mistake_id: index + 1,
          said: item.said,
          corrected: item.corrected,
          came_back: seed.heard[index]?.heard === 'came_back',
        }));
      }
      function view(of: Lesson) {
        return {
          day: '2026-12-09',
          length: of.length,
          current: current(of),
          steps: orderOf(of).map((step) => ({ step, status: of.statuses[step] })),
          session_id: of.sessionId,
          retell: {
            prompt: seed.prompt,
            from_conversation: of.sessionId !== null,
            round_seconds: isBelowTarget() ? [120, 90, 60] : [120],
            pace: seed.pace,
            is_below_target: isBelowTarget(),
          },
          retell_words_per_minute: of.retellWordsPerMinute,
          say_again: sayAgain(of),
          phrases: phrases(of),
          tomorrow: tomorrow(of),
        };
      }
      function step(args: Record<string, unknown>): Step {
        const named = args.step;
        const found = LONG.find((item) => item === named);
        if (!found) refuse('That step is not up next in today’s lesson.');
        return found;
      }
      function requireCurrent(of: Lesson, named: Step): void {
        if (current(of) !== named) refuse('That step is not up next in today’s lesson.');
      }
      function start(args: Record<string, unknown>) {
        if (!lesson) {
          const length: Length = args.length === 'long' ? 'long' : 'standard';
          lesson = {
            length,
            statuses: {
              fix_yesterday: seed.fixItems.length > 0 ? 'pending' : 'not_needed',
              phrases: seed.hasPhrasesStep ? 'pending' : 'not_needed',
              listen: 'pending',
              talk: 'pending',
              debrief: 'pending',
              lock_in: 'pending',
              retell: 'pending',
              write: 'pending',
            },
            sessionId: null,
            retellWordsPerMinute: null,
          };
        }
        return view(lesson);
      }
      function complete(args: Record<string, unknown>) {
        const of = today();
        const named = step(args);
        if (of.statuses[named] === 'done') return view(of);
        requireCurrent(of, named);
        if (named === 'talk') {
          if (typeof args.sessionId !== 'number') refuse('Finish the conversation first.');
          of.sessionId = args.sessionId;
        }
        if (named === 'retell') {
          if (typeof args.wordsPerMinute !== 'number') refuse('Finish the retelling first.');
          of.retellWordsPerMinute = args.wordsPerMinute;
        }
        of.statuses[named] = 'done';
        return view(of);
      }
      function skip(args: Record<string, unknown>) {
        const of = today();
        const named = step(args);
        if (of.statuses[named] === 'skipped') return view(of);
        requireCurrent(of, named);
        of.statuses[named] = 'skipped';
        if (named === 'talk') {
          of.statuses.debrief = 'not_needed';
          of.statuses.lock_in = 'not_needed';
        }
        return view(of);
      }
      type Said = { heard: string | null; passed: boolean };
      type FixResult = { passed: boolean; shown: boolean; typed: string | null };
      const fixes = seed.fixItems.map(() => ({
        result: null as FixResult | null,
        said: null as Said | null,
      }));
      function plain(text: string): string {
        return text
          .toLowerCase()
          .replace(/[^a-z' ]/g, '')
          .replace(/\s+/g, ' ')
          .trim();
      }
      function matches(expected: string, text: string): boolean {
        return plain(text).includes(plain(expected));
      }
      function fixView() {
        return {
          cards: seed.fixItems.map((item, position) => {
            const { result, said } = fixes[position];
            return {
              position,
              prompt: {
                mistake_id: 70 + position,
                question: item.question,
                context: null,
                said_words: item.said
                  .split(' ')
                  .map((text) => ({ text, flagged: item.flagged.includes(text) })),
                hint_kind: item.hint.kind,
                hint_label: item.hint.label,
                hint_line: item.hint.line,
                prefill: item.said,
              },
              result: result && {
                passed: result.passed,
                shown: result.shown,
                note: result.passed
                  ? 'You fixed it yourself.'
                  : result.shown
                    ? 'Here is the version to keep.'
                    : 'Not quite — here is the version to keep.',
                keep: item.corrected,
                typed: null,
                explanation: item.explanation,
                contrast: [],
                new_step: result.passed ? 2 : null,
              },
              said,
            };
          }),
        };
      }
      function fixAt(args: Record<string, unknown>) {
        const position = Number(args.position);
        const fix = fixes[position];
        if (!fix) refuse('That practice is no longer available.');
        return { fix, item: seed.fixItems[position] };
      }
      function answerFix(args: Record<string, unknown>) {
        const { fix, item } = fixAt(args);
        if (fix.result === null) {
          const answer = typeof args.answer === 'string' ? args.answer : null;
          fix.result = {
            passed: answer !== null && matches(item.corrected, answer),
            shown: answer === null,
            typed: answer,
          };
        }
        return fixView();
      }
      function sayFix(args: Record<string, unknown>) {
        const { fix, item } = fixAt(args);
        if (fix.result !== null && fix.said === null) {
          const heard = typeof args.transcript === 'string' ? args.transcript : null;
          fix.said = { heard, passed: heard !== null && matches(item.corrected, heard) };
        }
        return fixView();
      }
      const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
        start_fix_yesterday: fixView,
        answer_fix_yesterday: answerFix,
        say_fix_yesterday: sayFix,
        get_lesson: () => (lesson ? view(lesson) : null),
        start_lesson: start,
        complete_lesson_step: complete,
        skip_lesson_step: skip,
      };
      internals.invoke = async (command, args = {}) => {
        const handler = handlers[command];
        if (!handler) return originalInvoke(command, args);
        harness.calls.push({ command, args });
        return handler(args);
      };
    }, this.seed);
  }

  constructor(private readonly page: Page) {}
}
