export type ProgressSeed = {
  week_starts: string[];
  mistakes: {
    per_100_words: (number | null)[];
    improved: RuleChangeSeed | null;
    recurring: RuleChangeSeed | null;
  };
  own_speech: {
    per_week: (number | null)[];
    latest: { phrase: string; date: string }[];
  };
  habits: { word: string; per_100_words: (number | null)[] }[];
  crutches: {
    phrase: string;
    replacement: string;
    per_100_words: (number | null)[];
    is_done: boolean;
    done_on: string | null;
    calm_conversations: number;
    calm_needed: number;
  }[];
  connectors: {
    word: string;
    per_100_words: (number | null)[];
    is_done: boolean;
    done_on: string | null;
    streak: number;
    needed: number;
  }[];
  speaking: { minutes: (number | null)[]; average_answer_words: (number | null)[] };
  pace: PaceSeed;
};

type PaceSeed = {
  per_week: (number | null)[];
  conversations: { session_id: number; date: string; words_per_minute: number }[];
  recent: number | null;
  target: number;
  is_below_target: boolean;
};

type RuleChangeSeed = {
  title: string;
  earlier_per_100_words: number;
  recent_per_100_words: number;
  weeks_seen: number;
  example: { said: string; more_natural: string; date: string };
  after: { said: string; date: string } | null;
};

const WEEK_STARTS = [
  '2026-09-14',
  '2026-09-21',
  '2026-09-28',
  '2026-10-05',
  '2026-10-12',
  '2026-10-19',
  '2026-10-26',
  '2026-11-02',
];

const noWeeks = WEEK_STARTS.map(() => null);

export const emptyProgress: ProgressSeed = {
  week_starts: WEEK_STARTS,
  mistakes: { per_100_words: noWeeks, improved: null, recurring: null },
  own_speech: { per_week: noWeeks, latest: [] },
  habits: [],
  crutches: [],
  connectors: [],
  speaking: { minutes: noWeeks, average_answer_words: noWeeks },
  pace: { per_week: noWeeks, conversations: [], recent: null, target: 120, is_below_target: false },
};

export const steadyProgress: ProgressSeed = {
  week_starts: WEEK_STARTS,
  mistakes: {
    per_100_words: [6.5, 5.8, null, 4.2, 3.9, null, 3.1, 2.4],
    improved: {
      title: 'Articles',
      earlier_per_100_words: 2.5,
      recent_per_100_words: 0.8,
      weeks_seen: 5,
      example: {
        said: 'I bought car yesterday',
        more_natural: 'I bought a car yesterday',
        date: '2026-09-15',
      },
      after: { said: 'I bought a new car last week', date: '2026-11-04' },
    },
    recurring: {
      title: 'Prepositions',
      earlier_per_100_words: 1.2,
      recent_per_100_words: 1.1,
      weeks_seen: 6,
      example: {
        said: 'I am agree with you',
        more_natural: 'I agree with you',
        date: '2026-11-03',
      },
      after: null,
    },
  },
  own_speech: {
    per_week: [0, 1, null, 1, 2, null, 2, 3],
    latest: [
      { phrase: 'figure out', date: '2026-11-03' },
      { phrase: 'carry on', date: '2026-10-28' },
      { phrase: 'most of', date: '2026-10-15' },
    ],
  },
  habits: [
    { word: 'really', per_100_words: [4.1, 3.6, null, 3.0, 2.8, null, 2.2, 1.9] },
    { word: 'very', per_100_words: [3.0, null, null, 2.5, 2.4, null, 2.0, 1.5] },
  ],
  crutches: [
    {
      phrase: 'when we speak about',
      replacement: 'on the topic of',
      per_100_words: [4.2, 3.8, null, 2.9, 2.1, null, 1.4, 0.8],
      is_done: false,
      done_on: null,
      calm_conversations: 1,
      calm_needed: 3,
    },
    {
      phrase: 'a little bit',
      replacement: 'slightly',
      per_100_words: [2.2, 1.8, null, 0.9, 0.2, null, null, null],
      is_done: true,
      done_on: '2026-11-03',
      calm_conversations: 3,
      calm_needed: 3,
    },
  ],
  connectors: [
    {
      word: 'however',
      per_100_words: [null, null, 0, 0.4, null, 0.9, 1.1, 1.6],
      is_done: false,
      done_on: null,
      streak: 1,
      needed: 3,
    },
    {
      word: 'instead',
      per_100_words: [0, 0.3, 1.2, 1.4, null, null, null, null],
      is_done: true,
      done_on: '2026-11-03',
      streak: 3,
      needed: 3,
    },
  ],
  speaking: {
    minutes: [8, 12, null, 15, 18, null, 20, 24],
    average_answer_words: [14.2, 15.8, null, 18.1, 19.4, null, 22.0, 23.5],
  },
  pace: {
    per_week: [80, 82, null, 84, 85, null, 86, 89],
    conversations: [
      { session_id: 31, date: '2026-10-28', words_per_minute: 83 },
      { session_id: 32, date: '2026-11-02', words_per_minute: 91 },
      { session_id: 33, date: '2026-11-03', words_per_minute: 87 },
      { session_id: 34, date: '2026-11-04', words_per_minute: 84 },
    ],
    recent: 87,
    target: 120,
    is_below_target: true,
  },
};
