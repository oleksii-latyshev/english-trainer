import type { CheckInOverview } from '@/core/ipc/bindings/CheckInOverview';

export const quietOverview: CheckInOverview = {
  settings: {
    nudges: false,
    every: 'two_hours',
    quiet_from_minute: 19 * 60,
    quiet_to_minute: 8 * 60,
    weekdays_only: true,
  },
  construction: {
    id: 'it_turns_out',
    text: 'It turns out (that) …',
    meaning: "You found out something you didn't expect.",
    when: 'You share news or a surprising result.',
    example: 'It turns out the bug was in the cache, not the API.',
  },
  focus: null,
  snoozed_until_ms: null,
};

export const focusOverview: CheckInOverview = {
  ...quietOverview,
  focus: {
    title: 'Subject-verb agreement',
    summary: 'The verb agrees with its subject in number and person.',
  },
};
