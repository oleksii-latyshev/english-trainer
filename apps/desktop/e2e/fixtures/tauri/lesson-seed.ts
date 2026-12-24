import type { FixItemSeed, HeardSeed, LessonPhraseSeed } from '../../data/lesson';

export type Pace = { recent: number; target: number };

export type LessonSeed = {
  fixItems: readonly FixItemSeed[];
  heard: readonly HeardSeed[];
  hasPhrasesStep: boolean;
  phrases: readonly LessonPhraseSeed[];
  pace: Pace | null;
  prompt: string;
};
