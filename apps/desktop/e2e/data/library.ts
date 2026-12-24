import type {
  LearningMemoryView,
  MemoryUsageEvidence,
  MistakeRecord,
  PhraseCardRecord,
} from '@/core/ipc';

const DAY_MS = 24 * 60 * 60 * 1000;
const NOW = Date.now();

const phrase: PhraseCardRecord = {
  id: 11,
  phrase: 'figure out',
  kind: 'phrasal_verb',
  normalized_phrase: 'figure out',
  meaning_or_note: 'to find the answer',
  session_id: 41,
  sequence: 2,
  session_topic: 'Daily stand-up',
  created_at: NOW - 3 * DAY_MS,
  last_reviewed_at: null,
  next_review_at: NOW - DAY_MS,
  interval_days: 3,
  ease_factor: 2.5,
  status: 'improving',
  is_due: true,
  times_used_on_own: 1,
  origins: [],
  translation: null,
};

const secondPhrase: PhraseCardRecord = {
  ...phrase,
  id: 12,
  phrase: 'stale data',
  kind: 'phrase',
  normalized_phrase: 'stale data',
  meaning_or_note: '',
  session_topic: 'Explaining a bug',
  next_review_at: NOW + 12 * DAY_MS,
  interval_days: 14,
  status: 'stable',
  is_due: false,
  times_used_on_own: 3,
  origins: [],
  translation: null,
};

const mistake: MistakeRecord = {
  id: 21,
  normalized_key: 'grammar:most of',
  category: 'grammar',
  original_example: 'the most part of',
  corrected_example: 'most of',
  explanation: '“Most” already means the biggest part, so English says “most of the users”.',
  times_seen: 4,
  times_correct_afterwards: 1,
  last_seen_at: NOW - DAY_MS,
  last_reviewed_at: null,
  next_review_at: NOW + DAY_MS,
  interval_days: 1,
  ease_factor: 2.5,
  status: 'learning',
  is_due: false,
};

export const libraryMemory: LearningMemoryView = {
  phrase_cards: [phrase, secondPhrase],
  mistakes: [mistake],
  due_count: 1,
};

export const figureOutEvidence: MemoryUsageEvidence = {
  item_type: 'phrase',
  item_id: phrase.id,
  distinct_session_count: 1,
  streak: 1,
  events: [
    {
      id: 1,
      item_type: 'phrase',
      item_id: phrase.id,
      session_id: 41,
      sequence: 3,
      origin: 'assessment',
      original_turn_time: NOW - 2 * DAY_MS,
      outcome: 'correct',
      exact_excerpt: 'we still need to figure out why the keys expire',
      confidence: 0.95,
      created_at: NOW - 2 * DAY_MS,
    },
    {
      id: 2,
      item_type: 'phrase',
      item_id: phrase.id,
      session_id: 40,
      sequence: 1,
      origin: 'assessment',
      original_turn_time: NOW - 5 * DAY_MS,
      outcome: 'with_help',
      exact_excerpt: 'I will figure out it tomorrow',
      confidence: 0.95,
      created_at: NOW - 5 * DAY_MS,
    },
    {
      id: 3,
      item_type: 'phrase',
      item_id: phrase.id,
      session_id: 39,
      sequence: 2,
      origin: 'assessment',
      original_turn_time: NOW - 6 * DAY_MS,
      outcome: 'uncertain',
      exact_excerpt: 'maybe I can figure something',
      confidence: 0.4,
      created_at: NOW - 6 * DAY_MS,
    },
  ],
};

function daysAgo(days: number): number {
  const today = new Date();
  return new Date(today.getFullYear(), today.getMonth(), today.getDate() - days, 9).getTime();
}

function isoDay(timestamp: number): string {
  const day = new Date(timestamp);
  const month = String(day.getMonth() + 1).padStart(2, '0');
  return `${day.getFullYear()}-${month}-${String(day.getDate()).padStart(2, '0')}`;
}

const lessonOrigin = {
  origin: 'phrase_of_the_day' as const,
  lesson_day: isoDay(daysAgo(1)),
  added_at: daysAgo(1),
};

const dictionaryCard: PhraseCardRecord = {
  ...phrase,
  id: 31,
  phrase: 'keep track of',
  kind: 'phrasal_verb',
  normalized_phrase: 'keep track of',
  meaning_or_note: 'to follow something so you always know how it is going',
  session_id: null,
  sequence: null,
  session_topic: undefined,
  created_at: daysAgo(1),
  next_review_at: daysAgo(0),
  status: 'learning',
  is_due: true,
  times_used_on_own: 0,
  origins: [lessonOrigin],
  translation: { native_language: 'ru', translation: 'следить за' },
};

export const dictionaryMemory: LearningMemoryView = {
  phrase_cards: [
    {
      ...dictionaryCard,
      id: 35,
      phrase: 'figure out',
      normalized_phrase: 'figure out',
      session_id: 41,
      session_topic: 'Daily stand-up',
      created_at: daysAgo(3),
      next_review_at: daysAgo(-5),
      is_due: false,
      origins: [{ origin: 'debrief', lesson_day: null, added_at: daysAgo(3) }],
      translation: null,
    },
    dictionaryCard,
    {
      ...dictionaryCard,
      id: 32,
      phrase: 'sort out',
      normalized_phrase: 'sort out',
      created_at: daysAgo(1) + 60_000,
      next_review_at: daysAgo(0) + 60_000,
      translation: { native_language: 'ru', translation: 'разобраться с' },
    },
    {
      ...dictionaryCard,
      id: 33,
      phrase: 'trade-off',
      kind: 'phrase',
      normalized_phrase: 'trade-off',
      meaning_or_note: 'what you give up to get something else',
      created_at: daysAgo(0),
      next_review_at: daysAgo(-3),
      is_due: false,
      origins: [{ origin: 'other_app', lesson_day: null, added_at: daysAgo(0) }],
      translation: { native_language: 'ru', translation: 'компромисс' },
    },
  ],
  mistakes: [],
  due_count: 2,
};
