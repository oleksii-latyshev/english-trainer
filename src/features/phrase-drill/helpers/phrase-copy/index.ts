import type {
  EarlierPhrase,
  NextPhraseStep,
  PhraseCard,
  PhraseMaterial,
  PhraseSource,
  PhraseStage,
} from '@/core/phrase-drill';

export const PHRASE_STAGE_NAMES = ['Meet', 'Build', 'Fill', 'Use'] as const;

const STAGE_INDEX: Record<PhraseStage, number> = { meet: 0, build: 1, fill: 2, use: 3 };

const BUBBLES: Record<PhraseStage, string> = {
  meet: 'A few phrases you needed lately. Meet them first.',
  build: 'Now build the sentence.',
  fill: 'Now fill the gap.',
  use: '',
};

const SOURCE_LABELS: Record<Exclude<PhraseSource, 'plain_word'>, string> = {
  word_gap: 'A word you were missing',
  calque: 'Instead of a Russian pattern',
  linking_word: 'Linking word of the week',
  upgrade: 'One step up',
  debrief: 'From your Debrief',
  topic: 'For today’s topic',
};

export const MEMORY_NOTE = 'Saved to Memory. It comes back in your reviews.';

export const FILL_INTRO = 'Type the phrase that fits. Change its form if the sentence needs it.';

export const NO_PHRASES = 'No phrases today';

export const USE_USED_NOTE = 'Eva checks the rest of the sentence in the Debrief.';

export const USE_MISSED_NOTE = 'Try once more, or keep it for the talk.';

export const SUMMARY_NOTE = 'All of them are in Memory. Review: tomorrow.';

export const EARLIER_TITLE = 'Back from earlier';

export const EARLIER_BUBBLE = 'A few phrases from earlier days are due. Say them in English.';

export const EARLIER_ASK = 'Say it in English';

export type EarlierNote = {
  readonly passed: boolean;
  readonly title: string;
  readonly note: string;
};

export function earlierLine(index: number, total: number): string {
  return `Phrase ${index + 1} of ${total} · Due for review`;
}

export function earlierNote(
  phrase: string,
  result: NonNullable<EarlierPhrase['result']>,
): EarlierNote {
  if (result.answer === null) {
    return { passed: false, title: 'Here it is.', note: 'It stays due and comes back tomorrow.' };
  }
  if (result.used && result.counted) {
    return { passed: true, title: 'You remembered it.', note: 'It moves up in Memory.' };
  }
  if (result.used) {
    return {
      passed: true,
      title: 'Right.',
      note: 'Typed answers keep it due. Say it aloud next time to move it up.',
    };
  }
  return {
    passed: false,
    title: `I did not ${result.counted ? 'hear' : 'see'} “${phrase}”.`,
    note: 'It comes back tomorrow.',
  };
}

export type Highlighted = { readonly text: string; readonly isMatch: boolean };

export function stageIndex(stage: PhraseStage): number {
  return STAGE_INDEX[stage];
}

export function stageName(stage: PhraseStage): string {
  return PHRASE_STAGE_NAMES[STAGE_INDEX[stage]] ?? '';
}

export function sourceLabel(source: PhraseSource, note: string | null): string {
  if (source === 'plain_word') return note ? `Instead of “${note}”` : 'Instead of a plain word';
  return SOURCE_LABELS[source];
}

export function materialSourceLabel(material: PhraseMaterial): string {
  return sourceLabel(material.source, material.source_note);
}

export function sourceNoteLine(material: PhraseMaterial): string | null {
  return material.source === 'plain_word' ? null : material.source_note;
}

export function bubbleText(stage: PhraseStage, question: string): string {
  return stage === 'use' ? question : BUBBLES[stage];
}

export function headLine(step: NextPhraseStep, total: number): string {
  return `Phrase ${step.position + 1} of ${total} · ${stageName(step.stage)}`;
}

export function answerInstruction(phrase: string): string {
  return `Answer Eva in a sentence or two. Use ${phrase}.`;
}

export function buildInstruction(meaning: string): string {
  return `Tap the words in order. Meaning: ${meaning}`;
}

export function meetLabel(isLast: boolean): string {
  return isLast ? 'Start practising' : 'Next phrase';
}

export function summaryTitle(count: number): string {
  return count === 1 ? '1 phrase for today’s talk.' : `${count} phrases for today’s talk.`;
}

export function readyLabel(card: PhraseCard): string {
  return card.use_result.used ? 'Ready to use' : 'Needs practice';
}

export const SAY_IT_ONCE = 'Now say it aloud once.';

export function buildNote(isShown: boolean, passed: boolean): string {
  if (isShown) return 'Here is one way to say it';
  return passed ? 'Built it' : 'Close — here is one way to say it';
}

export function fillNote(
  isShown: boolean,
  passed: boolean,
  typed: string | null,
  expected: string,
): string {
  if (isShown || typed === null) return 'Here it is.';
  if (passed) return 'Right.';
  return `Not quite. You wrote “${typed}”; the sentence needs “${expected}”.`;
}

export function usedNote(phrase: string, used: boolean): string {
  return used ? 'You used it.' : `I did not hear “${phrase}”.`;
}

export function placedAnswer(words: readonly string[], placed: readonly number[]): string {
  return placed.map((index) => words[index] ?? '').join(' ');
}

function bareWord(word: string): string {
  return word.toLowerCase().replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu, '');
}

function bareWords(text: string): readonly string[] {
  return text
    .split(/\s+/)
    .map(bareWord)
    .filter((word) => word !== '');
}

function sameWords(left: string, right: string): boolean {
  return bareWords(left).join(' ') === bareWords(right).join(' ');
}

function holdsRun(words: readonly string[], run: readonly string[]): boolean {
  return run.length > 0 && ` ${words.join(' ')} `.includes(` ${run.join(' ')} `);
}

export function acceptedBuilds(material: PhraseMaterial): readonly string[] {
  return material.build_accepted.length > 0 ? material.build_accepted : [material.build_sentence];
}

export function alsoAccepted(material: PhraseMaterial): string | null {
  const others = acceptedBuilds(material).filter(
    (version) => !sameWords(version, material.build_sentence),
  );
  if (others.length === 0) return null;
  return `Also accepted: ${others.map((version) => `“${version}”`).join(', ')}`;
}

export function buildMissNote(material: PhraseMaterial, answer: string): string {
  const words = bareWords(answer);
  const distractor = material.build_distractors.find((tile) => words.includes(bareWord(tile)));
  if (distractor !== undefined) return `“${distractor}” does not belong in this sentence.`;
  if (words.length < bareWords(material.build_sentence).length) {
    return 'Some words are still missing.';
  }
  if (!material.forms.some((form) => holdsRun(words, bareWords(form)))) {
    return `Keep “${material.phrase}” in one piece.`;
  }
  return 'The words are in a different order.';
}

export function placedMarks(
  words: readonly string[],
  placed: readonly number[],
  accepted: readonly string[],
): readonly boolean[] {
  const versions = accepted.map(bareWords);
  return placed.map((index, at) =>
    versions.some((version) => bareWord(words[index] ?? '') === version[at]),
  );
}

export function poolIndexes(words: readonly string[], placed: readonly number[]): number[] {
  return words.map((_, index) => index).filter((index) => !placed.includes(index));
}

function escaped(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

export function highlight(text: string, forms: readonly string[]): readonly Highlighted[] {
  const found = [...forms].filter((form) => form !== '').sort((a, b) => b.length - a.length);
  if (found.length === 0) return [{ text, isMatch: false }];
  const pattern = new RegExp(`(${found.map(escaped).join('|')})`, 'gi');
  return text
    .split(pattern)
    .map((part, index) => ({ text: part, isMatch: index % 2 === 1 }))
    .filter((part) => part.text !== '');
}

export function entryAt(entries: readonly PhraseCard[], position: number): PhraseCard | undefined {
  return entries.find((entry) => entry.position === position);
}
