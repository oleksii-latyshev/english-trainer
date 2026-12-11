import type { LessonStepId, LessonView } from '../../types';

export const STEP_ORDER: readonly LessonStepId[] = [
  'fix_yesterday',
  'phrases',
  'talk',
  'debrief',
  'lock_in',
  'retell',
  'result',
];

export const STEP_LABELS: Readonly<Record<LessonStepId, string>> = {
  fix_yesterday: 'Fix yesterday',
  phrases: 'Phrases',
  talk: 'Talk',
  debrief: 'Debrief',
  lock_in: 'Lock it in',
  retell: 'Say it again',
  result: 'Result',
};

export type StripState = 'done' | 'skipped' | 'current' | 'pending';

export type StripItem = {
  readonly step: LessonStepId;
  readonly label: string;
  readonly number: number;
  readonly state: StripState;
};

export function stepNumber(step: LessonStepId): number {
  return STEP_ORDER.indexOf(step) + 1;
}

function stateOf(view: LessonView, step: LessonStepId): StripState {
  if (step === view.current) return 'current';
  const status = view.steps.find((item) => item.step === step)?.status;
  if (status === 'done') return 'done';
  if (status === 'skipped' || status === 'not_needed') return 'skipped';
  return 'pending';
}

export function stripItems(view: LessonView): readonly StripItem[] {
  return STEP_ORDER.map((step) => ({
    step,
    label: STEP_LABELS[step],
    number: stepNumber(step),
    state: stateOf(view, step),
  }));
}
