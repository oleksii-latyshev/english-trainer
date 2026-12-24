import type { TurnFeedback } from '../../types';

export type StarLine = {
  readonly missing: string;
  readonly note: string;
};

const PART_LABEL = {
  situation: 'Situation',
  task: 'Task',
  action: 'Action',
  result: 'Result',
} as const;

export function starLine(feedback: TurnFeedback): StarLine | null {
  const star = feedback.star;
  if (!star || star.missing.length === 0) return null;
  return {
    missing: star.missing.map((part) => PART_LABEL[part]).join(', '),
    note: star.note,
  };
}
