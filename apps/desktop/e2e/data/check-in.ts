import type { CheckInOverview } from '@/core/ipc/bindings/CheckInOverview';
import type { SayItPrompt } from '@/core/ipc/bindings/SayItPrompt';
import type { SelfTalkResult } from '@/core/ipc/bindings/SelfTalkResult';

export const quietOverview: CheckInOverview = {
  settings: {
    nudges: false,
    per_day: 'sometimes',
    quiet_from_minute: 19 * 60,
    quiet_to_minute: 8 * 60,
    weekdays_only: true,
    app_kind_questions: false,
    card: false,
  },
  construction: {
    id: 'it_turns_out',
    text: 'It turns out (that) …',
    meaning: "You found out something you didn't expect.",
    when: 'You share news or a surprising result.',
    example: 'It turns out the bug was in the cache, not the API.',
  },
  phrase_of_hour: {
    hour: 14,
    phrase: 'It turns out (that) …',
    meaning: "You found out something you didn't expect.",
    when: 'You share news or a surprising result.',
    example: {
      before: 'The bug was in the cache, not the API: ',
      mark: 'it turns out',
      after: ' the key was wrong.',
    },
    source: 'construction',
    position: 0,
    of: 0,
  },
  focus: null,
  snoozed_until_ms: null,
  prompt_status: { kind: 'on' },
  self_talk_question: null,
};

export const focusOverview: CheckInOverview = {
  ...quietOverview,
  focus: {
    title: 'Subject-verb agreement',
    summary: 'The verb agrees with its subject in number and person.',
  },
};

export const focusOnOverview: CheckInOverview = {
  ...quietOverview,
  prompt_status: { kind: 'focus' },
};

export const editorQuestionOverview: CheckInOverview = {
  ...quietOverview,
  self_talk_question: "You're in the editor — what are you fixing and why?",
};

export const selfTalkSpoken =
  'Right now I review a pull request and I explain the team what changed before the deploy.';

export const twoSelfTalkFixes: SelfTalkResult = {
  fixes: [
    {
      said: 'I explain the team what changed',
      better: 'I explain to the team what changed',
      why: 'Explain takes to before the person: you explain something to someone.',
      contrast: [
        { label: 'Use', sentence: 'I explain to the team what changed.' },
        { label: 'Not', sentence: 'I explain the team what changed.' },
      ],
      calque: { phrase: 'объясняю команде', language: 'ru' },
    },
    {
      said: 'Right now I review a pull request',
      better: "Right now I'm reviewing a pull request",
      why: 'For something happening at this moment English uses the present continuous.',
      contrast: [
        { label: 'Use', sentence: "Right now I'm reviewing a pull request." },
        { label: 'Not', sentence: 'Right now I review a pull request.' },
      ],
      calque: null,
    },
  ],
};

export const sayItPrompts: SayItPrompt[] = [
  {
    id: 1,
    cue: 'Я сегодня устал, однако продолжаю работать.',
    target: 'however',
    target_kind: 'phrase',
  },
  {
    id: 2,
    cue: 'Мы решили проблему с кэшем до релиза.',
    target: 'sort out',
    target_kind: 'phrase',
  },
];
