import type {
  CheckInOverviewSchema,
  CheckInSettingsSchema,
  ConstructionAttemptSchema,
  IpcDecodeError,
  IpcError,
  SayItCheckSchema,
  SayItPromptSchema,
  SelfTalkResultSchema,
} from '@/core/ipc';

export type CheckInOverview = typeof CheckInOverviewSchema.Type;

export type CheckInSettings = typeof CheckInSettingsSchema.Type;

export type ConstructionCard = CheckInOverview['construction'];

export type ConstructionAttempt = typeof ConstructionAttemptSchema.Type;

export type SelfTalkResult = typeof SelfTalkResultSchema.Type;

export type SelfTalkFix = SelfTalkResult['fixes'][number];

export type SayItPrompt = typeof SayItPromptSchema.Type;

export type SayItCheck = typeof SayItCheckSchema.Type;

export type SayItInput = 'spoken' | 'typed';

export type CheckInFailure = IpcError | IpcDecodeError;

export type OpenRequest = { readonly path: string; readonly id: number };
