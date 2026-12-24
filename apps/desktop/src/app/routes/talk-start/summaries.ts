import type { DueMemory } from '@/core/learning-memory';
import type { SessionDetails } from '@/core/practice-session';
import type { InterviewKind } from '@/features/mock-interview';
import type { PracticeOptions } from '@/features/practice-setup';
import type { RolePlayKind } from '@/features/role-play';
import type { ReviewSummary } from '@/screens/talk-start';

const INTERVIEW_TOPICS = {
  hr: 'job_interview_hr',
  behavioural: 'job_interview_behavioural',
  technical: 'job_interview_technical',
} as const;

export function interviewStartOptions(kind: InterviewKind): PracticeOptions {
  return {
    topic_id: INTERVIEW_TOPICS[kind],
    topic_custom: null,
    duration_goal_seconds: null,
    practice_mode: 'voice',
    mock_interview: true,
  };
}

export function rolePlayStartOptions(kind: RolePlayKind): PracticeOptions {
  return {
    topic_id: `role_play_${kind}`,
    topic_custom: null,
    duration_goal_seconds: null,
    practice_mode: 'voice',
    mock_interview: true,
  };
}

export function reviewSummary(due: DueMemory): ReviewSummary | undefined {
  if (due.tag !== 'ready') return undefined;
  const card = due.nextDuePhrase;
  return {
    dueCount: due.dueCount,
    nextPhrase: card && {
      phrase: card.phrase,
      topic: card.session_topic ?? undefined,
      note: card.meaning_or_note,
    },
  };
}

export function openSessionOf(session: SessionDetails | undefined) {
  if (!session) return undefined;
  return {
    topicLabel: session.topicLabel,
    startedAt: session.startedAt,
    durationGoalSeconds: session.durationGoalSeconds,
    activeDurationMs: session.activeDurationMs,
    isMistakePractice: session.isMistakePractice,
    turnCount: session.turnCount,
    targetTurns: session.targetTurns,
  };
}
