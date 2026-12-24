import { Context, Effect, Layer, Schema, Stream } from 'effect';
import {
  DebriefSelfFixSchema,
  ExerciseViewSchema,
  FixYesterdayViewSchema,
  Ipc,
  IpcEvents,
  invokeCommand,
  invokeUnitCommand,
  LockInAnsweredSchema,
  LockInOfferSchema,
  LockInViewSchema,
  MISTAKES_UPDATED_EVENT,
  MistakeDetailSchema,
  MistakeGroupsSchema,
  MistakesUpdatedSchema,
  RuleCardViewSchema,
  RunViewSchema,
} from '@/core/ipc';
import type {
  DebriefSelfFix,
  ExerciseView,
  FixYesterdayView,
  InputKind,
  LockInAnswered,
  LockInOffer,
  LockInView,
  MistakeDetail,
  MistakeGroups,
  MistakesFailure,
  RuleCard,
  RuleKey,
  RunTarget,
  RunView,
} from '../types';

function targetArgs(target: RunTarget) {
  switch (target.kind) {
    case 'due':
      return { kind: 'due' };
    case 'one':
      return { kind: 'one', id: target.id };
    case 'rule':
      return { kind: 'rule', ruleKey: target.ruleKey };
  }
}

type MistakesServiceShape = {
  readonly groups: Effect.Effect<MistakeGroups, MistakesFailure>;
  readonly detail: (id: number) => Effect.Effect<MistakeDetail, MistakesFailure>;
  readonly ruleCard: (ruleKey: RuleKey) => Effect.Effect<RuleCard, MistakesFailure>;
  readonly archive: (id: number) => Effect.Effect<void, MistakesFailure>;
  readonly retryLesson: (id: number) => Effect.Effect<void, MistakesFailure>;
  readonly startRun: (target: RunTarget) => Effect.Effect<RunView, MistakesFailure>;
  readonly run: (runId: number) => Effect.Effect<RunView, MistakesFailure>;
  readonly answer: (
    runId: number,
    position: number,
    answer: string,
    input: InputKind,
  ) => Effect.Effect<ExerciseView, MistakesFailure>;
  readonly check: (runId: number, position: number) => Effect.Effect<ExerciseView, MistakesFailure>;
  readonly retryCheck: (attemptId: number) => Effect.Effect<void, MistakesFailure>;
  readonly finish: (runId: number) => Effect.Effect<RunView, MistakesFailure>;
  readonly lockIn: (sessionId: number) => Effect.Effect<LockInOffer | null, MistakesFailure>;
  readonly startLockIn: (sessionId: number) => Effect.Effect<LockInView, MistakesFailure>;
  readonly answerLockIn: (
    lockInId: number,
    answer: string,
    input: InputKind,
  ) => Effect.Effect<LockInAnswered, MistakesFailure>;
  readonly showLockInAnswer: (lockInId: number) => Effect.Effect<LockInAnswered, MistakesFailure>;
  readonly debriefSelfFix: (
    sessionId: number,
    sequence: number,
  ) => Effect.Effect<DebriefSelfFix | null, MistakesFailure>;
  readonly answerDebriefSelfFix: (
    sessionId: number,
    sequence: number,
    answer: string | null,
    input: InputKind,
  ) => Effect.Effect<DebriefSelfFix | null, MistakesFailure>;
  readonly startFixYesterday: () => Effect.Effect<FixYesterdayView, MistakesFailure>;
  readonly answerFixYesterday: (
    position: number,
    answer: string | null,
    input: InputKind,
  ) => Effect.Effect<FixYesterdayView, MistakesFailure>;
  readonly sayFixYesterday: (
    position: number,
    transcript: string | null,
  ) => Effect.Effect<FixYesterdayView, MistakesFailure>;
  readonly updates: Stream.Stream<void>;
};

export class MistakesService extends Context.Service<MistakesService, MistakesServiceShape>()(
  'core/mistakes/MistakesService',
) {
  static readonly layer = Layer.effect(
    MistakesService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      const events = yield* IpcEvents;
      return {
        groups: invokeCommand(ipc, 'list_mistake_groups', MistakeGroupsSchema),
        detail: (id) => invokeCommand(ipc, 'get_mistake', MistakeDetailSchema, { id }),
        ruleCard: (ruleKey) => invokeCommand(ipc, 'get_rule_card', RuleCardViewSchema, { ruleKey }),
        archive: (id) => invokeUnitCommand(ipc, 'archive_mistake', { id }),
        retryLesson: (id) => invokeUnitCommand(ipc, 'retry_mistake_lesson', { id }),
        startRun: (target) =>
          invokeCommand(ipc, 'start_mistake_run', RunViewSchema, targetArgs(target)),
        run: (runId) => invokeCommand(ipc, 'get_mistake_run', RunViewSchema, { runId }),
        answer: (runId, position, answer, input) =>
          invokeCommand(ipc, 'answer_mistake_step', ExerciseViewSchema, {
            runId,
            position,
            answer,
            input,
          }),
        check: (runId, position) =>
          invokeCommand(ipc, 'check_mistake_answer', ExerciseViewSchema, { runId, position }),
        retryCheck: (attemptId) => invokeUnitCommand(ipc, 'retry_mistake_check', { attemptId }),
        finish: (runId) => invokeCommand(ipc, 'finish_mistake_run', RunViewSchema, { runId }),
        lockIn: (sessionId) =>
          invokeCommand(ipc, 'get_lock_in', Schema.NullOr(LockInOfferSchema), { sessionId }),
        startLockIn: (sessionId) =>
          invokeCommand(ipc, 'start_lock_in', LockInViewSchema, { sessionId }),
        answerLockIn: (lockInId, answer, input) =>
          invokeCommand(ipc, 'answer_lock_in', LockInAnsweredSchema, { lockInId, answer, input }),
        showLockInAnswer: (lockInId) =>
          invokeCommand(ipc, 'show_lock_in_answer', LockInAnsweredSchema, { lockInId }),
        debriefSelfFix: (sessionId, sequence) =>
          invokeCommand(ipc, 'get_debrief_self_fix', Schema.NullOr(DebriefSelfFixSchema), {
            sessionId,
            sequence,
          }),
        answerDebriefSelfFix: (sessionId, sequence, answer, input) =>
          invokeCommand(ipc, 'answer_debrief_self_fix', Schema.NullOr(DebriefSelfFixSchema), {
            sessionId,
            sequence,
            answer,
            input,
          }),
        startFixYesterday: () => invokeCommand(ipc, 'start_fix_yesterday', FixYesterdayViewSchema),
        answerFixYesterday: (position, answer, input) =>
          invokeCommand(ipc, 'answer_fix_yesterday', FixYesterdayViewSchema, {
            position,
            answer,
            input,
          }),
        sayFixYesterday: (position, transcript) =>
          invokeCommand(ipc, 'say_fix_yesterday', FixYesterdayViewSchema, {
            position,
            transcript,
          }),
        updates: events
          .listen(MISTAKES_UPDATED_EVENT, MistakesUpdatedSchema)
          .pipe(Stream.map(() => undefined)),
      };
    }),
  );
}
