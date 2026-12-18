export type PhraseSeed = {
  readonly phrase: string;
  readonly forms: readonly string[];
  readonly source: string;
  readonly source_note: string | null;
  readonly said: string;
  readonly better: string;
  readonly meaning: string;
  readonly when: string;
  readonly not_when: string;
  readonly pattern: string;
  readonly collocations: readonly string[];
  readonly examples: readonly string[];
  readonly build_sentence: string;
  readonly build?: {
    readonly accepted: readonly string[];
    readonly distractors: readonly string[];
    readonly prompt: string;
  };
  readonly gap: { readonly before: string; readonly answer: string; readonly after: string };
  readonly hint: string;
  readonly question: string;
};

export type EarlierSeed = {
  readonly phrase: string;
  readonly forms: readonly string[];
  readonly prompt: string;
  readonly language: string | null;
  readonly sentence: string;
};

export const earlierPhrases: readonly EarlierSeed[] = [
  {
    phrase: 'sort out',
    forms: ['sort out', 'sorted out', 'sorts out'],
    prompt: 'Мне нужно разобраться с этой ошибкой до релиза.',
    language: 'ru',
    sentence: 'I need to sort out this bug before the release.',
  },
  {
    phrase: 'keep track of',
    forms: ['keep track of', 'kept track of', 'keeps track of'],
    prompt: 'Follow how something changes over time.',
    language: null,
    sentence: 'We keep track of every bug in one shared board.',
  },
];

export const phrases: readonly PhraseSeed[] = [
  {
    phrase: 'Kanban board',
    forms: ['Kanban board', 'Kanban boards'],
    source: 'word_gap',
    source_note: 'From your talk on Tuesday',
    said: 'We have a Kanban workbench.',
    better: 'We have a Kanban board in Jira.',
    meaning: 'The board where a team moves task cards from To do to Done.',
    when: 'You talk about how the team tracks work.',
    not_when: 'You mean a long list of future work. That is the backlog.',
    pattern: 'a / the / our Kanban board',
    collocations: ['on the board', 'a sprint board'],
    examples: [
      'I moved the ticket to Done on our Kanban board.',
      'The Kanban board shows what is blocked.',
    ],
    build_sentence: 'I moved the ticket to Done on our Kanban board',
    build: {
      accepted: [
        'I moved the ticket to Done on our Kanban board',
        'On our Kanban board I moved the ticket to Done',
      ],
      distractors: ['desk'],
      prompt: 'Я перенёс задачу в Done на нашей канбан-доске.',
    },
    gap: {
      before: 'Every morning we look at the ',
      answer: 'Kanban board',
      after: ' and pick the next task.',
    },
    hint: 'K… b…',
    question: 'How does your team keep track of tasks?',
  },
  {
    phrase: 'on top of that',
    forms: ['on top of that'],
    source: 'plain_word',
    source_note: 'also',
    said: 'The release was late, also the demo broke.',
    better: 'The release was late. On top of that, the demo broke.',
    meaning: 'Adds one more point, often a bigger one.',
    when: 'You add one more problem or point.',
    not_when: 'You add something small. Then also is fine.',
    pattern: 'Sentence. On top of that, sentence.',
    collocations: [],
    examples: ['The release was late. On top of that, the demo broke.'],
    build_sentence: 'It is cheaper and on top of that it is faster',
    gap: {
      before: 'The task was hard. ',
      answer: 'On top of that',
      after: ', the spec kept changing.',
    },
    hint: 'O… t… o… t…',
    question: 'What made your last sprint hard?',
  },
];
