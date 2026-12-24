export type DrillSeed = {
  key: string;
  phrase: string;
  said: string | null;
  meaning: string;
  when: string;
  not_when: string;
  examples: { before: string; phrase: string; after: string }[];
  gap_before: string;
  gap_after: string;
  gap_answer: string;
  forms: string[];
  question: string;
};

export const DRILL_SESSION_ID = 1;

export const drillItems: DrillSeed[] = [
  {
    key: 'roll-out-a-fix',
    phrase: 'roll out a fix',
    said: 'we made a fix and gave it to the users',
    meaning: 'To release a correction to everyone who uses the product.',
    when: 'You talk about shipping a bug fix to users.',
    not_when: 'The fix is only written and not released yet.',
    examples: [
      { before: 'We ', phrase: 'rolled out a fix', after: ' the same evening.' },
      { before: 'They plan to ', phrase: 'roll out a fix', after: ' next week.' },
    ],
    gap_before: 'When the bug hit production, the team ',
    gap_after: ' within an hour.',
    gap_answer: 'rolled out a fix',
    forms: ['roll out a fix', 'rolled out a fix', 'rolls out a fix'],
    question: 'What happens in your team when users find a serious bug?',
  },
  {
    key: 'stand-out',
    phrase: 'stand out',
    said: 'it is very different from others',
    meaning: 'To be easy to notice because it is better or different.',
    when: 'One thing is clearly different from the rest.',
    not_when: 'Two things are only a bit different.',
    examples: [
      { before: 'Her work really ', phrase: 'stands out', after: '.' },
      { before: 'What ', phrase: 'stood out', after: ' in the interview?' },
    ],
    gap_before: 'Of all the candidates, one ',
    gap_after: ' because of her questions.',
    gap_answer: 'stood out',
    forms: ['stand out', 'stands out', 'stood out'],
    question: 'Which tool in your daily work do you like the most, and why?',
  },
  {
    key: 'keep-track-of',
    phrase: 'keep track of',
    said: null,
    meaning: 'To follow something so you always know how it goes.',
    when: 'You follow tasks, numbers or people over time.',
    not_when: 'You look at something only once.',
    examples: [
      { before: 'I use a board to ', phrase: 'keep track of', after: ' my tasks.' },
      { before: 'Who ', phrase: 'keeps track of', after: ' the budget?' },
    ],
    gap_before: 'A simple list helps me ',
    gap_after: ' what is left.',
    gap_answer: 'keep track of',
    forms: ['keep track of', 'keeps track of', 'kept track of'],
    question: 'How do you plan your week at work?',
  },
];

export const SAID_FIRST = 'We roll out a fix the same day.';
export const SAID_SECOND_MISS = 'I like my editor because it really stands for me.';
export const SAID_THIRD = 'I keep track of my tasks on a board.';
export const SAID_SECOND_RETRY = 'My editor really stands out.';
