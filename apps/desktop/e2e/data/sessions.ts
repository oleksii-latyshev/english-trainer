import type { FinishedPracticeSession, SpeechEngineStatus } from '@/core/ipc';
import type { PracticeDialogue } from '@/core/ipc/bindings/PracticeDialogue';
import type { PracticeSession } from '@/core/ipc/bindings/PracticeSession';

export const unavailableSpeechStatus: SpeechEngineStatus = {
  server: 'not_running',
  failure: null,
  is_live_transcript_available: false,
};

export function emptyDialogue(session: PracticeSession): PracticeDialogue {
  return {
    session_id: session.session_id,
    opening_question: session.opening_question,
    turns: [],
    input_sources: [],
    reply_times_ms: [],
    answer_durations_ms: [],
    help_used: [],
    debrief_words: [],
    debrief_wins: [],
    habits: [],
    focus_rule: null,
    role_play: null,
    coaching: [],
  };
}

export const initialSession: PracticeSession = {
  session_id: 41,
  opening_question: 'What is one tool that makes your work easier?',
  turn_count: 0,
  target_turns: 8,
  retry_evidence: [],
  topic_id: 'work_technology',
  topic_label: 'Work & technology',
  topic_custom: null,
  duration_goal_seconds: 600,
  active_duration_ms: 0,
  started_at: 1_800_000_000_000,
  is_clock_running: false,
  practice_mode: 'voice',
  practice_phase: 'speaking',
  written_turn_count: 0,
  spoken_turn_count: 0,
  is_mistake_practice: false,
  interview: null,
  role_play: null,
  phrases: [],
};

export const finishedSession: FinishedPracticeSession = {
  session_id: 41,
  finished: true,
  turn_count: 0,
  target_turns: 8,
  duration_ms: 0,
  topic_label: 'Work & technology',
  duration_goal_seconds: 600,
  numbers: {
    speaking_time: { duration_ms: null, trend: { kind: 'first' } },
    words_per_minute: { value: null, trend: { kind: 'first' } },
    average_answer: { words: null, trend: { kind: 'first' } },
  },
  recurring_mistakes: [],
  pending_coaching: 1,
  is_coaching_paused: false,
  practice_mode: 'voice',
  practice_phase: 'speaking',
  written_turn_count: 0,
  spoken_turn_count: 0,
  is_mistake_practice: false,
};

export const openingQuestion = 'What is one tool that makes your work easier?';
export const fakeReply = 'That sounds useful.';
export const fakeFollowUp = 'How did you choose it?';
export const noAudio = { mediaRequests: 0, speechRequests: 0 };
export const writtenAnswer = 'I use a small task board to plan my day.';
