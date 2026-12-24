import { LENGTH_CHOICES, MODE_CHOICES, TOPIC_CHOICES } from '../../constants';
import type { PracticeSelection } from '../../types';

const SEPARATOR = ' · ';

function modeLabel(selection: PracticeSelection): string {
  return MODE_CHOICES.find((choice) => choice.id === selection.mode)?.label ?? '';
}

function topicLabel(selection: PracticeSelection): string {
  const custom = selection.customTopic.trim();
  if (selection.topic === 'free_topic' && custom.length > 0) return custom;
  return TOPIC_CHOICES.find((choice) => choice.id === selection.topic)?.label ?? '';
}

function lengthLabel(selection: PracticeSelection): string {
  return LENGTH_CHOICES.find((choice) => choice.value === selection.duration)?.label ?? '';
}

export function selectionSummary(selection: PracticeSelection): string {
  return [modeLabel(selection), topicLabel(selection), lengthLabel(selection)].join(SEPARATOR);
}
