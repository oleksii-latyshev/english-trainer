export const lessonPrompt =
  'Earlier you were asked: What is one tool that makes your work easier? Tell me the whole story.';

export const slowPace = { recent: 87, target: 120 } as const;

export const onTargetPace = { recent: 130, target: 120 } as const;

export type HeardSeed = {
  readonly corrected: string;
  readonly heard: 'kept' | 'came_back' | 'not_said';
};

export type FixItemSeed = {
  readonly question: string;
  readonly said: string;
  readonly flagged: readonly string[];
  readonly corrected: string;
  readonly hint: { readonly kind: string; readonly label: string; readonly line: string };
  readonly explanation: string;
};

export const fixItems: readonly FixItemSeed[] = [
  {
    question: 'What did you do last weekend?',
    said: 'I have went to the sea.',
    flagged: ['have', 'went'],
    corrected: 'I went to the sea.',
    hint: {
      kind: 'tense',
      label: 'Tense',
      line: 'Which time does this talk about: finished, or up to now?',
    },
    explanation: 'Last weekend is a finished time, so English uses the past simple: I went.',
  },
  {
    question: 'How do you get to work?',
    said: 'I go to work by the bus.',
    flagged: ['the'],
    corrected: 'I go to work by bus.',
    hint: { kind: 'article', label: 'Article', line: 'Does this need a, an, the, or nothing?' },
    explanation: 'By takes a means of transport without an article: by bus, by car.',
  },
];

export const heardAgain: readonly HeardSeed[] = [
  { corrected: fixItems[0].corrected, heard: 'kept' },
  { corrected: fixItems[1].corrected, heard: 'came_back' },
];

export type LessonPhraseSeed = {
  readonly phrase: string;
  readonly meaning: string;
  readonly inConversation: string | null;
  readonly inSayAgain: string | null;
};

export const lessonPhrases: readonly LessonPhraseSeed[] = [
  {
    phrase: 'keep track of',
    meaning: 'To follow something over time so you always know where it is.',
    inConversation: 'I use a list to keep track of my tasks.',
    inSayAgain: 'Now I keep track of every change.',
  },
  {
    phrase: 'sort out',
    meaning: 'To fix a problem or put something in order.',
    inConversation: null,
    inSayAgain: 'We sorted out the build in an hour.',
  },
  {
    phrase: 'come up with',
    meaning: 'To think of an idea or a plan.',
    inConversation: 'I came up with a simple script.',
    inSayAgain: null,
  },
];
