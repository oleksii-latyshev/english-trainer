import type { LessonStepId, LessonStepStatus, LessonView } from '../types';

type Overrides = {
  readonly length?: LessonView['length'];
  readonly current?: LessonStepId;
  readonly statuses?: Partial<Record<Exclude<LessonStepId, 'result'>, LessonStepStatus>>;
  readonly sessionId?: number | null;
  readonly retell?: Partial<LessonView['retell']>;
  readonly retellWordsPerMinute?: number | null;
  readonly sayAgain?: LessonView['say_again'];
  readonly phrases?: LessonView['phrases'];
  readonly tomorrow?: LessonView['tomorrow'];
};

const STANDARD: readonly Exclude<LessonStepId, 'result'>[] = [
  'fix_yesterday',
  'phrases',
  'talk',
  'debrief',
  'lock_in',
  'retell',
];

const LONG: readonly Exclude<LessonStepId, 'result'>[] = [
  'fix_yesterday',
  'phrases',
  'listen',
  'talk',
  'debrief',
  'lock_in',
  'retell',
  'write',
];

export function lessonView(overrides: Overrides = {}): LessonView {
  const length = overrides.length ?? 'standard';
  return {
    day: '2026-12-09',
    length,
    current: overrides.current ?? 'fix_yesterday',
    steps: (length === 'long' ? LONG : STANDARD).map((step) => ({
      step,
      status: overrides.statuses?.[step] ?? 'pending',
    })),
    session_id: overrides.sessionId ?? null,
    retell: {
      prompt: 'Earlier you were asked: Where did you travel? Tell me the whole story.',
      from_conversation: true,
      round_seconds: [120, 90, 60],
      pace: { recent: 87, target: 120 },
      is_below_target: true,
      ...overrides.retell,
    },
    retell_words_per_minute: overrides.retellWordsPerMinute ?? null,
    say_again: overrides.sayAgain ?? null,
    phrases: overrides.phrases ?? [],
    tomorrow: overrides.tomorrow ?? [],
  };
}
