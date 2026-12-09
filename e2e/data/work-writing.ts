import type { WorkSituation } from '@/core/ipc/bindings/WorkSituation';

export const workSituation: WorkSituation = {
  kind: 'slack_reply',
  from: 'Maria (product manager) · #release',
  message: 'Hey! Can we ship the export fix today? The client keeps asking.',
  context: 'The fix is merged, but QA found one failing test on Safari. You need one more day.',
  ask: 'Your reply in the thread',
};

export const workDraft =
  'Hi Maria, fix is merged but QA find one failing test in Safari. I think we can not to ship it today, sorry. I will fix test tomorrow and will write you.';

export const workParts = [
  'Hi Maria, the export fix is merged, but QA found one failing test on Safari.',
  'I would rather not ship it today.',
  'I will fix the test tomorrow morning and let you know by noon.',
];

export const workFeedback = {
  improved: workParts.join(' '),
  dimensions: [
    { dimension: 'correctness', ok: false, note: 'Past tense and two small words.' },
    { dimension: 'tone', ok: false, note: 'Sorry sounds unsure. Say no, then give a plan.' },
    { dimension: 'concision', ok: true, note: 'Three sentences, one point each.' },
    { dimension: 'phrasing', ok: false, note: 'Let you know is how people say it at work.' },
  ],
  fixes: [
    {
      original: 'QA find one failing test',
      better: 'QA found one failing test',
      why: 'It already happened, so the past tense: found.',
    },
    {
      original: 'I think we can not to ship it today, sorry.',
      better: 'I would rather not ship it today.',
      why: 'After can there is no to. I would rather not says no politely and sounds sure.',
    },
  ],
  diff: [
    { text: 'Hi', mark: 'kept' },
    { text: 'Maria,', mark: 'kept' },
    { text: 'the', mark: 'missing' },
    { text: 'export', mark: 'missing' },
    { text: 'fix', mark: 'kept' },
    { text: 'is', mark: 'kept' },
    { text: 'merged', mark: 'kept' },
    { text: 'find', mark: 'wrong' },
    { text: 'found', mark: 'missing' },
  ],
  parts: workParts,
} as const;

export const SAID_ALL = [
  'hi maria the export fix is merged but QA found one failing test on Safari',
  'I would not ship it today',
  'I will fix the test tomorrow morning and let you know by noon',
];
