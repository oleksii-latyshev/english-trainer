import type { AnswerShape } from '../../types';

type Part = AnswerShape['ratings'][number]['part'];
type Status = AnswerShape['ratings'][number]['status'];

const PART_LABELS: Record<Part, string> = {
  point: 'Point',
  reason: 'Reason',
  example: 'Example',
  wrap_up: 'Wrap-up',
};

export function partLabel(part: Part): string {
  return PART_LABELS[part];
}

export function chipLabel(part: Part, status: Status): string {
  const label = partLabel(part);
  if (status === 'present') return `✓ ${label}`;
  if (status === 'weak') return `${label} buried`;
  return `No ${label.toLowerCase()}`;
}
