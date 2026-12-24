import type { CrutchCard } from '@/core/ipc/bindings/CrutchCard';

export const crutchCard: CrutchCard = {
  phrase: 'when we speak about',
  why: 'It opens almost every answer. A native speaker would just name the topic, or say "on the topic of".',
  calque: { phrase: 'когда речь идёт о', language: 'ru' },
  replacements: ['on the topic of', 'as for', 'about'],
  in_session: 6,
  trend: [13, 15, 12, 7, 6],
  example: {
    before: 'Yes, ',
    said_phrase: 'when we speak about',
    replacement: 'on the topic of',
    after: ' work, I like my team.',
  },
  calm_conversations: 0,
  calm_needed: 3,
  is_done: false,
  since: '2026-12-01',
};

export const calmCrutchCard: CrutchCard = {
  ...crutchCard,
  in_session: 0,
  trend: [15, 12, 7, 6, 0],
  calm_conversations: 1,
};
