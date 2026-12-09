export type SelfFixSeed = {
  sequence: number;
  mistake_id: number;
  said: string;
  corrected: string;
  context: { before: string; after: string } | null;
  hint: { kind: string; label: string; line: string };
  explanation: string;
  contrast: { label: string; sentence: string }[];
  next_step: number;
};

export const tenseFix: SelfFixSeed = {
  sequence: 1,
  mistake_id: 21,
  said: 'I work in there',
  corrected: 'I have worked there',
  context: { before: '', after: 'since two years.' },
  hint: {
    kind: 'tense',
    label: 'Tense',
    line: 'Which time does this talk about: finished, or up to now?',
  },
  explanation:
    'Since two years describes a time that started in the past and goes on now, so English uses the present perfect: have worked.',
  contrast: [
    { label: 'Use', sentence: 'I have worked there for two years.' },
    { label: 'Not', sentence: 'I work in there since two years.' },
  ],
  next_step: 2,
};
