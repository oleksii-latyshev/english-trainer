import type { RuleKey } from '@/core/ipc/bindings/RuleKey';

export type LockInItemSeed = {
  mistake_id: number;
  rule_key: RuleKey;
  rule_title: string;
  rule_summary: string;
  question: string;
  said: string;
  corrected: string;
  lesson: string;
  accepted: string[];
  gaps: { start: number; end: number }[];
};

export const LOCK_IN_SESSION_ID = 1;

export const lockInItems: LockInItemSeed[] = [
  {
    mistake_id: 11,
    rule_key: 'subject_verb_agreement',
    rule_title: 'Subject-verb agreement',
    rule_summary: 'The verb agrees with its subject in number and person.',
    question: 'Where does he go after work?',
    said: 'He go home after work.',
    corrected: 'He goes home after work.',
    lesson: 'He, she and it take -s in the present.',
    accepted: [],
    gaps: [{ start: 1, end: 2 }],
  },
  {
    mistake_id: 12,
    rule_key: 'subject_verb_agreement',
    rule_title: 'Subject-verb agreement',
    rule_summary: 'The verb agrees with its subject in number and person.',
    question: 'Does she drink coffee?',
    said: 'She do not like coffee.',
    corrected: 'She does not like coffee.',
    lesson: 'She takes does, not do.',
    accepted: [],
    gaps: [{ start: 1, end: 2 }],
  },
  {
    mistake_id: 13,
    rule_key: 'prepositions',
    rule_title: 'Prepositions',
    rule_summary: 'Prepositions of time, place and direction are fixed with many words.',
    question: 'When did you get to work?',
    said: 'I arrived to the office at nine.',
    corrected: 'I arrived at the office at nine.',
    lesson: 'Arrive takes at for a place.',
    accepted: [],
    gaps: [{ start: 2, end: 3 }],
  },
];
