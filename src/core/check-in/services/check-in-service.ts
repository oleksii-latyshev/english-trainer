import { Context, Effect, Layer, Schema, type Stream } from 'effect';
import {
  CheckInOverviewSchema,
  CheckInSettingsSchema,
  ConstructionAttemptSchema,
  Ipc,
  IpcEvents,
  invokeCommand,
  invokeUnitCommand,
  SayItCheckSchema,
  SayItPromptSchema,
  SelfTalkResultSchema,
} from '@/core/ipc';
import type {
  CheckInFailure,
  CheckInOverview,
  CheckInSettings,
  ConstructionAttempt,
  SayItCheck,
  SayItInput,
  SayItPrompt,
  SelfTalkResult,
} from '../types';

const OPEN_IN_APP_EVENT = 'check-in-open-in-app';
const SAY_IT_EVENT = 'check-in-say-it';

type CheckInServiceShape = {
  readonly overview: Effect.Effect<CheckInOverview, CheckInFailure>;
  readonly saveSettings: (
    settings: CheckInSettings,
  ) => Effect.Effect<CheckInSettings, CheckInFailure>;
  readonly snooze: Effect.Effect<void, CheckInFailure>;
  readonly finish: Effect.Effect<void, CheckInFailure>;
  readonly tryConstruction: (
    constructionId: string,
    sentence: string,
  ) => Effect.Effect<ConstructionAttempt, CheckInFailure>;
  readonly nextSayIt: (phrase?: string) => Effect.Effect<SayItPrompt | null, CheckInFailure>;
  readonly answerSayIt: (
    promptId: number,
    answer: string,
    input: SayItInput,
  ) => Effect.Effect<SayItCheck, CheckInFailure>;
  readonly selfTalk: (transcript: string) => Effect.Effect<SelfTalkResult, CheckInFailure>;
  readonly hidePanel: Effect.Effect<void, CheckInFailure>;
  readonly openInApp: (path?: string) => Effect.Effect<void, CheckInFailure>;
  readonly openRequests: Stream.Stream<string>;
  readonly sayItRequests: Stream.Stream<null>;
};

export class CheckInService extends Context.Service<CheckInService, CheckInServiceShape>()(
  'core/check-in/CheckInService',
) {
  static readonly layer = Layer.effect(
    CheckInService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      const events = yield* IpcEvents;
      return {
        overview: invokeCommand(ipc, 'get_check_in_overview', CheckInOverviewSchema),
        saveSettings: (settings) =>
          invokeCommand(ipc, 'save_check_in_settings', CheckInSettingsSchema, { settings }),
        snooze: invokeUnitCommand(ipc, 'snooze_check_ins'),
        finish: invokeUnitCommand(ipc, 'finish_check_in'),
        tryConstruction: (constructionId, sentence) =>
          invokeCommand(ipc, 'try_construction', ConstructionAttemptSchema, {
            construction_id: constructionId,
            sentence,
          }),
        nextSayIt: (phrase) =>
          invokeCommand(
            ipc,
            'next_say_it_prompt',
            Schema.NullOr(SayItPromptSchema),
            phrase === undefined ? {} : { phrase },
          ),
        answerSayIt: (promptId, answer, input) =>
          invokeCommand(ipc, 'answer_say_it_prompt', SayItCheckSchema, {
            prompt_id: promptId,
            answer,
            input,
          }),
        selfTalk: (transcript) =>
          invokeCommand(ipc, 'self_talk_check_in', SelfTalkResultSchema, { transcript }),
        hidePanel: invokeUnitCommand(ipc, 'hide_check_in_panel'),
        openInApp: (path) =>
          invokeUnitCommand(ipc, 'open_in_main_window', path === undefined ? {} : { path }),
        openRequests: events.listen(OPEN_IN_APP_EVENT, Schema.String),
        sayItRequests: events.listen(SAY_IT_EVENT, Schema.Null),
      };
    }),
  );
}
