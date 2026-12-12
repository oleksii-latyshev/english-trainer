import type { RunStage, SpokenPartView } from '../../types';

export const STEPS = ['Write', 'Check', 'Say it'] as const;

export const MIN_WORDS = 3;

export const DIMENSION_NAMES = {
  correctness: 'Correctness',
  tone: 'Tone',
  concision: 'Concision',
  phrasing: 'Natural phrasing',
} as const;

export function stepOf(stage: RunStage): number {
  switch (stage.tag) {
    case 'pick':
    case 'loading':
    case 'write':
      return 0;
    case 'checking':
    case 'feedback':
      return 1;
    case 'say':
    case 'done':
      return 2;
  }
}

export function bubbleLine(stage: RunStage): string {
  switch (stage.tag) {
    case 'pick':
    case 'loading':
      return 'What do you need to write today?';
    case 'write':
      return 'Write it the way you would send it.';
    case 'checking':
      return 'Reading your message…';
    case 'feedback':
      return stage.feedback.fixes.length === 0
        ? 'This is ready to send. Now say it aloud.'
        : `Good start. ${stage.feedback.fixes.length === 1 ? 'One small fix' : `${stage.feedback.fixes.length} small fixes`}, then say it aloud.`;
    case 'say':
      return 'Read the part, hide it, then say it from memory.';
    case 'done':
      return 'Nice. That one is ready to send.';
  }
}

const LESSON_TITLE = 'Write it at work';

export function runTitle(isInLesson: boolean): string {
  return isInLesson ? LESSON_TITLE : 'Write for work';
}

export function headLine(stage: RunStage, kindLabel: string, isInLesson = false): string {
  if (stage.tag === 'pick' || stage.tag === 'loading')
    return isInLesson
      ? 'The same phrases, in a message to your team.'
      : 'Real tasks from your job, in English';
  if (stage.tag === 'say') {
    return `${kindLabel} · part ${stage.index + 1} of ${stage.feedback.parts.length}`;
  }
  return kindLabel;
}

export function wordCount(text: string): number {
  const trimmed = text.trim();
  return trimmed === '' ? 0 : trimmed.split(/\s+/).length;
}

export function wordCountLabel(text: string): string {
  const count = wordCount(text);
  return `${count} ${count === 1 ? 'word' : 'words'}`;
}

export function partLabel(index: number, total: number): string {
  return `Part ${index + 1} of ${total}`;
}

export function hiddenText(part: string): string {
  return part.replace(/[^\s]/g, '·');
}

export function missedCount(check: SpokenPartView): number {
  return check.words.filter((word) => !word.said).length;
}

export function missedLabel(check: SpokenPartView): string {
  const missed = missedCount(check);
  if (missed === 0) return 'All said';
  return `${missed} ${missed === 1 ? 'word' : 'words'} missed`;
}

export function checkedTitle(check: SpokenPartView): string {
  if (check.all_said) return 'All there.';
  const missing = check.words.filter((word) => !word.said).map((word) => `“${word.text}”`);
  if (missing.length === 1) return `Almost. ${missing[0]} is missing.`;
  return `Almost. ${missing.length} words are missing.`;
}
