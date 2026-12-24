import type { LearningItemType, LearningStatus } from '@/core/ipc';
import type { MemoryPhraseCard } from '@/core/learning-memory';

export type MemoryEntry = { readonly kind: 'phrase'; readonly card: MemoryPhraseCard };

export type DictionaryFilter = 'all' | 'phrase_of_the_day' | 'saved' | 'due';

export type DictionaryOrder = 'newest' | 'due';

export type ActiveStatus = Exclude<LearningStatus, 'archived'>;

export type StatusCounts = Readonly<Record<ActiveStatus, number>>;

export type EntryRef = { readonly itemType: LearningItemType; readonly itemId: number };

export type SayNow = {
  readonly isDisabled: boolean;
  readonly onSay: (ref: EntryRef) => void;
};
