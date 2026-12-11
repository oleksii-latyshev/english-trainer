import { Schema } from 'effect';
import type { AttemptComparison } from '../bindings/AttemptComparison';
import type { CoachingFailure } from '../bindings/CoachingFailure';
import type { DebriefWin } from '../bindings/DebriefWin';
import type { DebriefWord } from '../bindings/DebriefWord';
import type { FocusFeedback } from '../bindings/FocusFeedback';
import type { FocusRule } from '../bindings/FocusRule';
import type { Gap } from '../bindings/Gap';
import type { GoalCoverage } from '../bindings/GoalCoverage';
import type { GoalPointCheck } from '../bindings/GoalPointCheck';
import type { GoalStatus } from '../bindings/GoalStatus';
import type { Habit } from '../bindings/Habit';
import type { PhraseCheck } from '../bindings/PhraseCheck';
import type { PracticeDialogue } from '../bindings/PracticeDialogue';
import type { PracticeMode } from '../bindings/PracticeMode';
import type { PracticePhase } from '../bindings/PracticePhase';
import type { PracticeSession } from '../bindings/PracticeSession';
import type { RolePlayBrief } from '../bindings/RolePlayBrief';
import type { RolePlayDebrief } from '../bindings/RolePlayDebrief';
import type { StarCheck } from '../bindings/StarCheck';
import type { StarPart } from '../bindings/StarPart';
import type { StoredTurn } from '../bindings/StoredTurn';
import type { TurnCoaching } from '../bindings/TurnCoaching';
import type { TurnFeedback } from '../bindings/TurnFeedback';
import type { Upgrade } from '../bindings/Upgrade';
import type { WordToTake } from '../bindings/WordToTake';
import { bindingSchema } from './binding-schema';
import { AnsweredBySchema, InterviewProgressSchema, TalkPhraseSchema } from './conversation-turn';
import { FocusCategorySchema } from './learning';
import { RuleKeySchema } from './mistakes';

const Count = Schema.Int.check(Schema.isGreaterThanOrEqualTo(0));
const Identifier = Schema.Int.check(Schema.isGreaterThan(0));

export const PracticeModeSchema = bindingSchema<PracticeMode>()(
  Schema.Literals(['voice', 'text_chat', 'write_then_speak']),
);

export const PracticePhaseSchema = bindingSchema<PracticePhase>()(
  Schema.Literals(['writing', 'writing_review', 'speaking', 'speaking_review']),
);

const PhraseCheckSchema = bindingSchema<PhraseCheck>()(
  Schema.Struct({ phrase: Schema.String, said: Schema.Boolean }),
);

export const AttemptComparisonSchema = bindingSchema<AttemptComparison>()(
  Schema.Struct({
    turn_sequence: Identifier,
    original_transcript: Schema.String,
    retry_transcript: Schema.String,
    target: Schema.String,
    words_to_take: Schema.Array(PhraseCheckSchema),
    corrections: Schema.Array(PhraseCheckSchema),
  }),
);

const RolePlayBriefSchema = bindingSchema<RolePlayBrief>()(
  Schema.Struct({
    title: Schema.String,
    eva_role: Schema.String,
    situation: Schema.String,
    goal: Schema.String,
    points: Schema.Array(Schema.String),
  }),
);

const GoalStatusSchema = bindingSchema<GoalStatus>()(
  Schema.Literals(['checking', 'reached', 'not_reached']),
);

const GoalPointCheckSchema = bindingSchema<GoalPointCheck>()(
  Schema.Struct({
    label: Schema.String,
    is_met: Schema.Boolean,
    phrases: Schema.Array(Schema.String),
  }),
);

const RolePlayDebriefSchema = bindingSchema<RolePlayDebrief>()(
  Schema.Struct({
    title: Schema.String,
    goal: Schema.String,
    status: GoalStatusSchema,
    points: Schema.Array(GoalPointCheckSchema),
  }),
);

const GoalCoverageSchema = bindingSchema<GoalCoverage>()(
  Schema.Struct({ met: Schema.Array(Schema.String) }),
);

export const PracticeSessionSchema = bindingSchema<PracticeSession>()(
  Schema.Struct({
    session_id: Identifier,
    opening_question: Schema.String,
    turn_count: Count,
    target_turns: Identifier,
    retry_evidence: Schema.Array(AttemptComparisonSchema),
    topic_id: Schema.String,
    topic_label: Schema.String,
    topic_custom: Schema.NullOr(Schema.String),
    duration_goal_seconds: Schema.NullOr(Count),
    active_duration_ms: Count,
    started_at: Count,
    is_clock_running: Schema.Boolean,
    practice_mode: PracticeModeSchema,
    practice_phase: PracticePhaseSchema,
    written_turn_count: Count,
    spoken_turn_count: Count,
    is_mistake_practice: Schema.Boolean,
    interview: Schema.NullOr(InterviewProgressSchema),
    role_play: Schema.NullOr(RolePlayBriefSchema),
    phrases: Schema.Array(TalkPhraseSchema),
  }),
);

const StoredTurnSchema = bindingSchema<StoredTurn>()(
  Schema.Struct({
    learner: Schema.String,
    assistant_reply: Schema.String,
    assistant_question: Schema.String,
    answered_by: Schema.NullOr(AnsweredBySchema),
  }),
);

const FocusFeedbackSchema = bindingSchema<FocusFeedback>()(
  Schema.Struct({
    category: FocusCategorySchema,
    original: Schema.String,
    improved: Schema.String,
    explanation: Schema.String,
  }),
);

const UpgradeSchema = bindingSchema<Upgrade>()(
  Schema.Struct({
    original: Schema.String,
    improved: Schema.String,
    explanation: Schema.String,
  }),
);

const GapSchema = bindingSchema<Gap>()(
  Schema.Struct({
    original: Schema.String,
    word: Schema.String,
    meaning: Schema.String,
  }),
);

const WordToTakeSchema = bindingSchema<WordToTake>()(
  Schema.Struct({
    phrase: Schema.String,
    meaning: Schema.String,
    example: Schema.String,
  }),
);

const DebriefWordSchema = bindingSchema<DebriefWord>()(
  Schema.Struct({
    sequence: Identifier,
    phrase: Schema.String,
    meaning: Schema.String,
    example: Schema.String,
  }),
);

const HabitSchema = bindingSchema<Habit>()(
  Schema.Struct({
    word: Schema.String,
    from_rate: Schema.Number,
    to_rate: Schema.Number,
  }),
);

const FocusRuleSchema = bindingSchema<FocusRule>()(
  Schema.Struct({
    rule_key: RuleKeySchema,
    title: Schema.String,
    summary: Schema.String,
    in_session: Count,
    open: Count,
    came_back: Schema.Boolean,
  }),
);

const DebriefWinSchema = bindingSchema<DebriefWin>()(
  Schema.Struct({
    sequence: Identifier,
    phrase: Schema.String,
  }),
);

const StarPartSchema = bindingSchema<StarPart>()(
  Schema.Literals(['situation', 'task', 'action', 'result']),
);

const StarCheckSchema = bindingSchema<StarCheck>()(
  Schema.Struct({
    missing: Schema.Array(StarPartSchema),
    note: Schema.String,
  }),
);

export const TurnFeedbackSchema = bindingSchema<TurnFeedback>()(
  Schema.Struct({
    focus_feedback: Schema.Array(FocusFeedbackSchema),
    b2_rewrite: Schema.String,
    upgrades: Schema.Array(UpgradeSchema),
    gaps: Schema.Array(GapSchema),
    words_to_take: Schema.Array(WordToTakeSchema),
    star: Schema.optionalKey(StarCheckSchema),
    goal: Schema.optionalKey(GoalCoverageSchema),
  }),
);

const CoachingFailureSchema = bindingSchema<CoachingFailure>()(
  Schema.Literals(['signed_out', 'unavailable', 'timeout', 'other']),
);

export const TurnCoachingSchema = bindingSchema<TurnCoaching>()(
  Schema.Union([
    Schema.Struct({ state: Schema.Literal('pending') }),
    Schema.Struct({ state: Schema.Literal('paused') }),
    Schema.Struct({ state: Schema.Literal('failed'), reason: CoachingFailureSchema }),
    Schema.Struct({ state: Schema.Literal('ready'), feedback: TurnFeedbackSchema }),
  ]),
);

export const PracticeDialogueSchema = bindingSchema<PracticeDialogue>()(
  Schema.Struct({
    session_id: Identifier,
    opening_question: Schema.String,
    turns: Schema.Array(StoredTurnSchema),
    input_sources: Schema.Array(Schema.String),
    reply_times_ms: Schema.Array(Schema.NullOr(Count)),
    answer_durations_ms: Schema.Array(Schema.NullOr(Count)),
    help_used: Schema.Array(Schema.Boolean),
    coaching: Schema.Array(TurnCoachingSchema),
    debrief_words: Schema.Array(DebriefWordSchema),
    debrief_wins: Schema.Array(DebriefWinSchema),
    habits: Schema.Array(HabitSchema),
    focus_rule: Schema.NullOr(FocusRuleSchema),
    role_play: Schema.NullOr(RolePlayDebriefSchema),
  }),
);

export const COACHING_UPDATED_EVENT = 'coaching-updated';

export const CoachingUpdatedSchema = Schema.Struct({ session_id: Identifier });
