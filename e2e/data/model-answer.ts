export type AnswerGapSeed = {
  readonly sentence: number;
  readonly before: string;
  readonly after: string;
  readonly phrase: string;
  readonly answer: string;
};

export const modelAnswerQuestion = 'What made your last sprint hard?';

export const modelAnswerSentences = [
  'Our team tracks everything on the Kanban board.',
  'The release was late.',
  'On top of that, the demo broke.',
  'So we fixed it together.',
] as const;

export const modelAnswerPhrases = ['Kanban board', 'on top of that'] as const;

export const modelAnswerGaps: readonly AnswerGapSeed[] = [
  {
    sentence: 0,
    before: 'Our team tracks everything on the ',
    after: '.',
    phrase: 'Kanban board',
    answer: 'Kanban board',
  },
  {
    sentence: 2,
    before: '',
    after: ', the demo broke.',
    phrase: 'on top of that',
    answer: 'On top of that',
  },
];

export const shadowTakes = [
  'our team tracks everything on the Kanban board',
  'the release was late',
  'on top of that the demo broke',
  'so we fixed it together',
] as const;

export const shadowTakeMissingWord = 'our team everything on the Kanban board';
