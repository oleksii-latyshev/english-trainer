import type { LessonStepId, LessonView } from '../../types';

export const STEP_ORDER: readonly LessonStepId[] = [
  'fix_yesterday',
  'phrases',
  'listen',
  'talk',
  'debrief',
  'lock_in',
  'retell',
  'write',
  'result',
];

export const STEP_LABELS: Readonly<Record<LessonStepId, string>> = {
  fix_yesterday: 'Fix yesterday',
  phrases: 'Phrases',
  listen: 'Listen',
  talk: 'Talk',
  debrief: 'Debrief',
  lock_in: 'Lock it in',
  retell: 'Say it again',
  write: 'Write',
  result: 'Result',
};

export type StripState = 'done' | 'skipped' | 'current' | 'pending';

export type StripItem = {
  readonly step: LessonStepId;
  readonly label: string;
  readonly number: number;
  readonly state: StripState;
};

export function lessonSteps(view: LessonView): readonly LessonStepId[] {
  return STEP_ORDER.filter(
    (step) => step === 'result' || view.steps.some((item) => item.step === step),
  );
}

export function stepNumber(view: LessonView, step: LessonStepId): number {
  return lessonSteps(view).indexOf(step) + 1;
}

function stateOf(view: LessonView, step: LessonStepId): StripState {
  if (step === view.current) return 'current';
  const status = view.steps.find((item) => item.step === step)?.status;
  if (status === 'done') return 'done';
  if (status === 'skipped' || status === 'not_needed') return 'skipped';
  return 'pending';
}

export function stripItems(view: LessonView): readonly StripItem[] {
  return lessonSteps(view).map((step, index) => ({
    step,
    label: STEP_LABELS[step],
    number: index + 1,
    state: stateOf(view, step),
  }));
}
