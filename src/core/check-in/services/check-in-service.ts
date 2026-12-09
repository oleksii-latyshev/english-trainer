import { Context, Effect, Layer, Schema, type Stream } from 'effect';
import {
  CheckInOverviewSchema,
  CheckInSettingsSchema,
  ConstructionAttemptSchema,
  Ipc,
  IpcEvents,
  invokeCommand,
  invokeUnitCommand,
  SelfTalkResultSchema,
} from '@/core/ipc';
import type {
  CheckInFailure,
  CheckInOverview,
  CheckInSettings,
  ConstructionAttempt,
  SelfTalkResult,
} from '../types';

const OPEN_IN_APP_EVENT = 'check-in-open-in-app';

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
  readonly selfTalk: (transcript: string) => Effect.Effect<SelfTalkResult, CheckInFailure>;
  readonly hidePanel: Effect.Effect<void, CheckInFailure>;
  readonly openInApp: (path?: string) => Effect.Effect<void, CheckInFailure>;
  readonly openRequests: Stream.Stream<string>;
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
        selfTalk: (transcript) =>
          invokeCommand(ipc, 'self_talk_check_in', SelfTalkResultSchema, { transcript }),
        hidePanel: invokeUnitCommand(ipc, 'hide_check_in_panel'),
        openInApp: (path) =>
          invokeUnitCommand(ipc, 'open_in_main_window', path === undefined ? {} : { path }),
        openRequests: events.listen(OPEN_IN_APP_EVENT, Schema.String),
      };
    }),
  );
}
