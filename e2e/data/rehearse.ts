export type RehearseSeed = {
  session_id: number;
  sequence: number;
  question: string;
  said: string;
  better: string;
  phrases: string[];
};

export const REHEARSE_SESSION_ID = 1;

export const rehearseCards: RehearseSeed[] = [
  {
    session_id: REHEARSE_SESSION_ID,
    sequence: 1,
    question: 'Where does he go after work?',
    said: 'He go home after work.',
    better: 'He goes straight home after work.',
    phrases: ['goes straight home'],
  },
  {
    session_id: REHEARSE_SESSION_ID,
    sequence: 2,
    question: 'Does she drink coffee?',
    said: 'She do not like coffee.',
    better: 'She does not really like coffee.',
    phrases: ['does not really like'],
  },
  {
    session_id: REHEARSE_SESSION_ID,
    sequence: 3,
    question: 'When did you get to work?',
    said: 'I arrived to the office at nine.',
    better: 'I arrived at the office at nine sharp.',
    phrases: ['arrived at the office'],
  },
];

export const SAID_FIRST = 'He goes straight home after work.';
export const SAID_FIRST_MISS = 'He go home after work.';
export const SAID_SECOND = 'She does not really like coffee.';
export const SAID_THIRD = 'I arrived at the office at nine sharp.';
export const SAID_THIRD_MISS = 'I arrived to the office at nine.';
