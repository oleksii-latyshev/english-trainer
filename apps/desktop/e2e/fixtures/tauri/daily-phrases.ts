import type { Page } from '@playwright/test';
import type { EarlierSeed, PhraseSeed } from '../../data/daily-phrases';
import type { LessonBackend } from './lesson';

export class DailyPhrasesBackend {
  private phrases: readonly PhraseSeed[] = [];
  private earlier: readonly EarlierSeed[] = [];
  private transcript = '';

  constructor(
    private readonly page: Page,
    private readonly lesson: LessonBackend,
  ) {}

  withPhrases(phrases: readonly PhraseSeed[]): this {
    this.phrases = phrases;
    this.lesson.withPhrasesStep();
    return this;
  }

  withEarlier(earlier: readonly EarlierSeed[]): this {
    this.earlier = earlier;
    this.lesson.withPhrasesStep();
    return this;
  }

  hears(transcript: string): this {
    this.transcript = transcript;
    return this;
  }

  opensStepWithoutPhrases(): this {
    this.lesson.withPhrasesStep();
    return this;
  }

  async install(): Promise<void> {
    type Seed = {
      phrases: readonly PhraseSeed[];
      earlier: readonly EarlierSeed[];
      transcript: string;
    };
    await this.page.addInitScript(
      ({ phrases, earlier, transcript }: Seed) => {
        const harness = window.__ET_HARNESS__;
        const internals = window.__TAURI_INTERNALS__;
        const originalInvoke = internals.invoke;

        function refuse(message: string): never {
          throw { code: 'invalid_request', message };
        }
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
        type Stage = 'meet' | 'build' | 'fill' | 'use';
        type Outcome = { passed: boolean; answer: string | null };
        type Entry = {
          met: boolean;
          build: Outcome | null;
          fill: Outcome | null;
          use: { answer: string | null; used: boolean; tries: number; done: boolean };
        };
        const STAGES: Stage[] = ['meet', 'build', 'fill', 'use'];
        const MAX_USE_TRIES = 2;
        const entries: Entry[] = phrases.map(() => ({
          met: false,
          build: null,
          fill: null,
          use: { answer: null, used: false, tries: 0, done: false },
        }));
        function isDone(entry: Entry, stage: Stage): boolean {
          if (stage === 'meet') return entry.met;
          if (stage === 'build') return entry.build !== null;
          if (stage === 'fill') return entry.fill !== null;
          return entry.use.done;
        }
        function nextPhrase() {
          for (const stage of STAGES) {
            const position = entries.findIndex((entry) => !isDone(entry, stage));
            if (position >= 0) return { position, stage };
          }
          return null;
        }
        type EarlierOutcome = { answer: string | null; used: boolean; counted: boolean };
        const earlierResults: (EarlierOutcome | null)[] = earlier.map(() => null);
        function earlierView() {
          return earlier.map((seed, position) => ({
            position,
            phrase: seed.phrase,
            forms: seed.forms,
            prompt: { text: seed.prompt, native_language: seed.language },
            sentence: seed.sentence,
            result: earlierResults[position],
          }));
        }
        function answerEarlier(args: Record<string, unknown>) {
          const position = Number(args.position);
          const seed = earlier[position];
          if (!seed) refuse('That phrase is no longer available.');
          const text = typeof args.answer === 'string' ? args.answer.trim() : null;
          if (text === '') refuse('Write or say your answer first.');
          earlierResults[position] ??= {
            answer: text,
            used: text !== null && seed.forms.some((form) => matches(form, text)),
            counted: text !== null && args.input === 'spoken',
          };
          return phrasesView();
        }
        let reads = 0;
        function buildPrompt(phrase: PhraseSeed) {
          return phrase.build && reads > 1
            ? { text: phrase.build.prompt, native_language: 'Russian' }
            : { text: phrase.meaning, native_language: null };
        }
        function accepted(phrase: PhraseSeed): readonly string[] {
          return phrase.build?.accepted ?? [phrase.build_sentence];
        }
        function startPhrases() {
          reads += 1;
          return phrasesView();
        }
        function phrasesView() {
          return {
            earlier: earlierView(),
            entries: phrases.map((phrase, position) => ({
              position,
              material: {
                phrase: phrase.phrase,
                source: phrase.source,
                source_note: phrase.source_note,
                said: phrase.said,
                better: phrase.better,
                meaning: phrase.meaning,
                when: phrase.when,
                not_when: phrase.not_when,
                pattern: phrase.pattern,
                collocations: phrase.collocations,
                examples: phrase.examples,
                forms: phrase.forms,
                build_sentence: phrase.build_sentence,
                build_words: [
                  ...(phrase.build?.distractors ?? []),
                  ...phrase.build_sentence.split(' ').reverse(),
                ],
                build_accepted: accepted(phrase),
                build_distractors: phrase.build?.distractors ?? [],
                gap: phrase.gap,
                hint: phrase.hint,
                question: phrase.question,
                session_id: null,
              },
              build_prompt: buildPrompt(phrase),
              met: entries[position].met,
              build: entries[position].build,
              fill: entries[position].fill,
              use_result: entries[position].use,
            })),
            next: nextPhrase(),
          };
        }
        function apply(entry: Entry, phrase: PhraseSeed, stage: Stage, text: string | null) {
          if (stage === 'meet') entry.met = true;
          if (stage === 'build') {
            entry.build = {
              passed:
                text !== null && accepted(phrase).some((version) => plain(version) === plain(text)),
              answer: text,
            };
          }
          if (stage === 'fill') {
            entry.fill = {
              passed: text !== null && phrase.forms.some((form) => plain(form) === plain(text)),
              answer: text,
            };
          }
          if (stage === 'use') applyUse(entry, phrase, text);
        }
        function applyUse(entry: Entry, phrase: PhraseSeed, text: string | null) {
          if (text === null) {
            entry.use.done = true;
            return;
          }
          entry.use.answer = text;
          entry.use.used = phrase.forms.some((form) => matches(form, text));
          entry.use.tries += 1;
          entry.use.done = entry.use.used || entry.use.tries >= MAX_USE_TRIES;
        }
        function answerPhrase(args: Record<string, unknown>) {
          const position = Number(args.position);
          const stage = STAGES.find((item) => item === args.stage);
          const entry = entries[position];
          const phrase = phrases[position];
          if (!entry || !stage) refuse('That phrase is no longer available.');
          const text = typeof args.answer === 'string' ? args.answer.trim() : null;
          if (stage !== 'meet' && text === '') refuse('Write or say an answer first.');
          if (isDone(entry, stage)) return phrasesView();
          const next = nextPhrase();
          if (!next || next.position !== position || next.stage !== stage) {
            refuse('That is not the next step of today’s phrases.');
          }
          apply(entry, phrase, stage, text);
          return phrasesView();
        }
        function todayPhrases() {
          return phrases.map((phrase, position) => ({
            phrase: phrase.phrase,
            forms: phrase.forms,
            meaning: phrase.meaning,
            when: phrase.when ?? null,
            example: phrase.examples[0] ?? null,
            source: phrase.source,
            use_answer: entries[position].use.answer,
            used: entries[position].use.used,
          }));
        }
        type TalkPin = { phrase: string; used: boolean };
        let pins: TalkPin[] = [];
        async function startTalk(args: Record<string, unknown>) {
          const session = Object(await originalInvoke('start_practice_session', args));
          const options = Object(args.options ?? {});
          pins = options.phrases_of_the_day
            ? phrases.map((phrase) => ({ phrase: phrase.phrase, used: false }))
            : [];
          const withPins = { ...session, phrases: pins };
          harness.activeSession = withPins;
          return withPins;
        }
        async function sendTurn(args: Record<string, unknown>) {
          const turn = Object(await originalInvoke('send_practice_turn', args));
          if (pins.length === 0) return turn;
          const transcript = typeof args.transcript === 'string' ? args.transcript : '';
          pins = pins.map((pin, position) => ({
            ...pin,
            used: pin.used || phrases[position].forms.some((form) => matches(form, transcript)),
          }));
          const hint = pins.find((pin) => !pin.used)?.phrase;
          return { ...turn, phrases: pins, ...(hint ? { phrase_hint: hint } : {}) };
        }
        const talkHandlers: Record<string, (args: Record<string, unknown>) => Promise<unknown>> = {
          start_practice_session: startTalk,
          send_practice_turn: sendTurn,
        };
        const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
          start_daily_phrases: startPhrases,
          answer_daily_phrase: answerPhrase,
          answer_earlier_phrase: answerEarlier,
          get_today_phrases: todayPhrases,
          ...(transcript === ''
            ? {}
            : {
                transcribe_audio: () => ({ text: transcript, language: 'en', duration_ms: 2000 }),
              }),
        };
        internals.invoke = async (command, args = {}) => {
          const talkHandler = talkHandlers[command];
          if (talkHandler) return talkHandler(Object(args));
          const handler = handlers[command];
          if (!handler) return originalInvoke(command, args);
          harness.calls.push({ command, args });
          return handler(args);
        };
      },
      { phrases: this.phrases, earlier: this.earlier, transcript: this.transcript },
    );
  }
}
