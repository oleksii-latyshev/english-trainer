import type { DictionaryFilter } from '../../types';

type Copy = { title: string; hint: string };

const EMPTY_COPY: Readonly<Record<DictionaryFilter, Copy>> = {
  all: {
    title: 'No phrases saved yet',
    hint: 'Save one under an answer in a conversation, and it will wait here for review.',
  },
  phrase_of_the_day: {
    title: 'No phrases of the day yet',
    hint: 'The phrases of each lesson land here.',
  },
  saved: {
    title: 'Nothing saved by you yet',
    hint: 'Save a word from a Debrief or another app, and it will wait here.',
  },
  due: { title: 'Nothing due today', hint: 'Come back tomorrow.' },
};

export function emptyCopy(query: string, filter: DictionaryFilter): Copy {
  const trimmed = query.trim();
  if (trimmed) return { title: `Nothing matches “${trimmed}”`, hint: 'Try another word.' };
  return EMPTY_COPY[filter];
}
