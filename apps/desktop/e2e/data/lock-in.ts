import type { FixReason } from '@/core/ipc/bindings/FixReason';
import type { RuleKey } from '@/core/ipc/bindings/RuleKey';

export type LockInItemSeed = {
  mistake_id: number;
  rule_key: RuleKey;
  rule_title: string;
  reason: FixReason | null;
  rule_summary: string;
  question: string;
  said: string;
  corrected: string;
  explanation: string;
  contrast: { label: string; sentence: string }[];
  context: { before: string; after: string };
  accepted: string[];
  gaps: { start: number; end: number }[];
  hint: { kind: string; label: string; line: string };
};

export const LOCK_IN_SESSION_ID = 1;

export const lockInItems: LockInItemSeed[] = [
  {
    mistake_id: 11,
    rule_key: 'subject_verb_agreement',
    rule_title: 'Subject-verb agreement',
    reason: 'repeated',
    rule_summary: 'The verb agrees with its subject in number and person.',
    question: 'Where does he go after work?',
    said: 'He go home after work.',
    corrected: 'He goes home after work.',
    explanation:
      'In the present simple, he, she and it take a verb with -s: he goes. The bare verb go is only for I, you, we and they, so he go sounds wrong.',
    contrast: [
      { label: 'Use', sentence: 'He goes home after work.' },
      { label: 'Not', sentence: 'He go home after work.' },
    ],
    context: { before: 'In my opinion,', after: 'because he is tired.' },
    accepted: [],
    gaps: [{ start: 1, end: 2 }],
    hint: {
      kind: 'agreement',
      label: 'Agreement',
      line: 'Does the verb match who or what does it?',
    },
  },
  {
    mistake_id: 12,
    rule_key: 'subject_verb_agreement',
    rule_title: 'Subject-verb agreement',
    reason: 'repeated',
    rule_summary: 'The verb agrees with its subject in number and person.',
    question: 'Does she drink coffee?',
    said: 'She do not like coffee.',
    corrected: 'She does not like coffee.',
    explanation:
      'With she, the helper verb is does, not do. Use do only with I, you, we and they, so she do not sounds wrong.',
    contrast: [
      { label: 'Use', sentence: 'She does not like coffee.' },
      { label: 'Not', sentence: 'She do not like coffee.' },
    ],
    context: { before: 'Honestly,', after: 'because it is bitter.' },
    accepted: [],
    gaps: [{ start: 1, end: 2 }],
    hint: {
      kind: 'agreement',
      label: 'Agreement',
      line: 'Does the verb match who or what does it?',
    },
  },
  {
    mistake_id: 13,
    rule_key: 'prepositions',
    rule_title: 'Prepositions',
    reason: null,
    rule_summary: 'Prepositions of time, place and direction are fixed with many words.',
    question: 'When did you get to work?',
    said: 'I arrived to the office at nine.',
    corrected: 'I arrived at the office at nine.',
    explanation:
      'Arrive takes at for a building or a small place and in for a city. Arrived to is a word-for-word copy of other languages, so it sounds wrong.',
    contrast: [
      { label: 'Use', sentence: 'I arrived at the office.' },
      { label: 'Not', sentence: 'I arrived to the office.' },
    ],
    context: { before: 'Yesterday', after: 'because the bus was late.' },
    accepted: [],
    gaps: [{ start: 2, end: 3 }],
    hint: { kind: 'preposition', label: 'Preposition', line: 'Check the small linking word.' },
  },
];
