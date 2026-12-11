import type { LessonStepId, LessonStepStatus, LessonView, RetellHandoff } from '../../types';
import { STEP_LABELS, STEP_ORDER, stepNumber } from '../lesson-steps';

export type CardCopy = {
  readonly title: string;
  readonly detail: string;
  readonly action: string;
  readonly isDone: boolean;
};

export type ResultRow = {
  readonly step: LessonStepId;
  readonly label: string;
  readonly state: 'done' | 'skipped';
  readonly note: string;
};

const SECONDS_PER_MINUTE = 60;

export function cardCopy(view: LessonView | null): CardCopy {
  if (view === null) {
    return {
      title: 'Lesson of the day · about 15 min',
      detail: 'Fix yesterday, talk, Debrief, Lock it in, a short retell.',
      action: 'Start lesson',
      isDone: false,
    };
  }
  if (view.current === 'result') {
    return {
      title: 'Today’s lesson is done',
      detail: 'A new one is ready tomorrow.',
      action: 'See result',
      isDone: true,
    };
  }
  return {
    title: `Lesson of the day · step ${stepNumber(view.current)} of ${STEP_ORDER.length}`,
    detail: `Next: ${STEP_LABELS[view.current]}`,
    action: 'Continue lesson',
    isDone: false,
  };
}

export function skipLabel(step: LessonStepId): string {
  return step === 'debrief' ? 'Next step' : 'Skip this step';
}

export function clock(seconds: number): string {
  const minutes = Math.floor(seconds / SECONDS_PER_MINUTE);
  return `${minutes}:${String(seconds % SECONDS_PER_MINUTE).padStart(2, '0')}`;
}

function roundsLine(roundSeconds: readonly number[]): string {
  const [first = 0, ...rest] = roundSeconds;
  if (rest.length === 0) return `One round of ${clock(first)}.`;
  return `${[first, ...rest].map(clock).join(', then ')}.`;
}

export function retellHandoff(view: LessonView): RetellHandoff {
  const { prompt, from_conversation, round_seconds, pace } = view.retell;
  const paceSentence = pace
    ? ` Your pace is ${pace.recent} words a minute, target ${pace.target}.`
    : '';
  return {
    prompt,
    sourceLine: from_conversation ? 'From today’s conversation' : 'A fresh prompt',
    roundSeconds: round_seconds,
    paceLine: `${roundsLine(round_seconds)}${paceSentence}`,
  };
}

function statusNote(step: LessonStepId, status: LessonStepStatus): string {
  if (status === 'done') return 'Done';
  if (status === 'skipped') return 'Skipped';
  return step === 'fix_yesterday' ? 'Nothing due' : 'No conversation today';
}

function retellNote(view: LessonView, status: LessonStepStatus): string {
  const wordsPerMinute = view.retell_words_per_minute;
  if (status !== 'done' || wordsPerMinute === null) return statusNote('retell', status);
  const pace = `${wordsPerMinute} words a minute`;
  return view.retell.pace ? `${pace} · target ${view.retell.pace.target}` : pace;
}

export function resultRows(view: LessonView): readonly ResultRow[] {
  return view.steps.map(({ step, status }) => ({
    step,
    label: STEP_LABELS[step],
    state: status === 'done' ? 'done' : 'skipped',
    note: step === 'retell' ? retellNote(view, status) : statusNote(step, status),
  }));
}

export function stepsDoneLine(view: LessonView): string {
  const needed = view.steps.filter((item) => item.status !== 'not_needed');
  const done = needed.filter((item) => item.status === 'done');
  return `${done.length} of ${needed.length} steps today.`;
}
