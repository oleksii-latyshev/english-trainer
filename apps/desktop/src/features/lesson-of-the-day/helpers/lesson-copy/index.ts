import type {
  LessonLength,
  LessonStepId,
  LessonStepStatus,
  LessonView,
  RetellHandoff,
} from '../../types';
import { lessonSteps, STEP_LABELS, stepNumber } from '../lesson-steps';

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
const SAY_AGAIN_GOAL = 'Answer the opening question again. Use the fixes from Lock it in';
const FALLBACK_GOAL = 'Same topic, new telling. The words are already there.';
export const NO_TOMORROW_LINE = 'Nothing waits for tomorrow yet.';

type HeardFix = NonNullable<LessonView['say_again']>['fixes'][number];

type LessonPhrase = LessonView['phrases'][number];

export type TomorrowLine = {
  readonly mistakeId: number;
  readonly text: string;
  readonly note: string | null;
};

export const LENGTH_OPTIONS: readonly { readonly value: LessonLength; readonly label: string }[] = [
  { value: 'standard', label: 'Standard · 30–45 min' },
  { value: 'long', label: 'Long · about 1 hour' },
];

const START_COPY: Readonly<Record<LessonLength, Pick<CardCopy, 'title' | 'detail'>>> = {
  standard: {
    title: 'Lesson of the day · 30–45 min',
    detail: 'Fix yesterday, phrases, talk, Debrief, Lock it in, say it again.',
  },
  long: {
    title: 'Lesson of the day · about an hour',
    detail:
      'Fix yesterday, phrases, Eva’s example to shadow, talk, Debrief, Lock it in, say it again, write it.',
  },
};

export function cardCopy(view: LessonView | null, length: LessonLength = 'standard'): CardCopy {
  if (view === null) {
    return { ...START_COPY[length], action: 'Start lesson', isDone: false };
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
    title: `Lesson of the day · step ${stepNumber(view, view.current)} of ${lessonSteps(view).length}`,
    detail: `${view.length === 'long' ? 'Long · ' : ''}Next: ${STEP_LABELS[view.current]}`,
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

function sayAgainGoal(phrases: readonly LessonPhrase[]): string {
  if (phrases.length === 0) return `${SAY_AGAIN_GOAL}.`;
  return `${SAY_AGAIN_GOAL} and today’s phrases: ${phrases.map((item) => item.phrase).join(', ')}.`;
}

export function retellHandoff(view: LessonView): RetellHandoff {
  const { prompt, from_conversation, round_seconds, pace } = view.retell;
  const paceSentence = pace
    ? ` Your pace is ${pace.recent} words a minute, target ${pace.target}.`
    : '';
  return {
    prompt,
    sourceLine: from_conversation ? 'From today’s conversation' : 'A fresh prompt',
    goalLine: from_conversation ? sayAgainGoal(view.phrases) : FALLBACK_GOAL,
    roundSeconds: round_seconds,
    paceLine: `${roundsLine(round_seconds)}${paceSentence}`,
  };
}

function statusNote(step: LessonStepId, status: LessonStepStatus): string {
  if (status === 'done') return 'Done';
  if (status === 'skipped') return 'Skipped';
  if (step === 'fix_yesterday') return 'Nothing due';
  if (step === 'phrases') return 'No phrases today';
  return 'No conversation today';
}

function retellNote(view: LessonView, status: LessonStepStatus): string {
  const wordsPerMinute = view.retell_words_per_minute;
  if (status !== 'done' || wordsPerMinute === null) return statusNote('retell', status);
  const pace = `${wordsPerMinute} words a minute`;
  return view.retell.pace ? `${pace} · target ${view.retell.pace.target}` : pace;
}

function rowNote(
  view: LessonView,
  step: LessonStepId,
  status: LessonStepStatus,
  listenNote: string | null,
): string {
  if (step === 'retell') return retellNote(view, status);
  if (step === 'listen' && listenNote !== null) return listenNote;
  return statusNote(step, status);
}

export function resultRows(
  view: LessonView,
  listenNote: string | null = null,
): readonly ResultRow[] {
  return view.steps.map(({ step, status }) => ({
    step,
    label: STEP_LABELS[step],
    state: status === 'done' ? 'done' : 'skipped',
    note: rowNote(view, step, status, listenNote),
  }));
}

export function stepsDoneLine(view: LessonView): string {
  const needed = view.steps.filter((item) => item.status !== 'not_needed');
  const done = needed.filter((item) => item.status === 'done');
  return `${done.length} of ${needed.length} steps today.`;
}

export function paceComparison(view: LessonView): string | null {
  const sayAgain = view.say_again;
  if (sayAgain === null) return null;
  const after = `${sayAgain.pace_after} words a minute`;
  const comparison = sayAgain.pace_before === null ? after : `${sayAgain.pace_before} → ${after}`;
  return view.retell.pace ? `${comparison} · target ${view.retell.pace.target}` : comparison;
}

const HEARD_NOTES: Readonly<Record<HeardFix['heard'], string>> = {
  kept: 'Kept the fix',
  came_back: 'Came back',
  not_said: 'Not said this time',
};

export function heardNote(heard: HeardFix['heard']): string {
  return HEARD_NOTES[heard];
}

export function phrasesUsedLine(phrases: readonly LessonPhrase[]): string {
  const used = phrases.filter((phrase) => phrase.in_conversation !== null);
  return `Phrases of the day · ${used.length} of ${phrases.length} used`;
}

export function phraseAgainNote(phrase: LessonPhrase): string {
  const before = phrase.in_conversation !== null;
  const after = phrase.in_say_again !== null;
  if (before && after) return 'Used both times';
  if (after) return 'New in Say it again';
  if (before) return 'Only in the conversation';
  return 'Not used yet';
}

export function tomorrowLines(view: LessonView): readonly TomorrowLine[] {
  return view.tomorrow.map((fix) => ({
    mistakeId: fix.mistake_id,
    text: fix.corrected,
    note: fix.came_back ? 'Came back today' : null,
  }));
}
