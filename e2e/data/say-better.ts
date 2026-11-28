export type SayBetterSeed = {
  session_id: number;
  sequence: number;
  question: string;
  said: string;
  target: string;
  words_to_take: string[];
  corrections: string[];
};

export const weekendCard: SayBetterSeed = {
  session_id: 11,
  sequence: 2,
  question: 'What did you do at the weekend?',
  said: 'I go to the mountains with friend.',
  target: 'I went to the mountains with a friend.',
  words_to_take: ['went to the mountains'],
  corrections: ['with a friend'],
};

export const workCard: SayBetterSeed = {
  session_id: 12,
  sequence: 1,
  question: 'Why are you learning English?',
  said: 'I need it for my work.',
  target: 'I need it to get ahead at work.',
  words_to_take: ['get ahead'],
  corrections: [],
};

export const SAID_BOTH = 'Last weekend I went to the mountains with a friend.';
export const SAID_NOTHING_NEW = 'I need it for my job.';
