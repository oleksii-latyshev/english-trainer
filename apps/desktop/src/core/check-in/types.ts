import type {
  CardKindSchema,
  CheckInOverviewSchema,
  CheckInSettingsSchema,
  IpcDecodeError,
  IpcError,
  SayItCheckSchema,
  SayItPromptSchema,
  SelfTalkResultSchema,
} from '@/core/ipc';

export type CheckInOverview = typeof CheckInOverviewSchema.Type;

export type CardKind = typeof CardKindSchema.Type;

export type CheckInSettings = typeof CheckInSettingsSchema.Type;

export type PromptStatus = CheckInOverview['prompt_status'];

export type HourPhrase = CheckInOverview['phrase_of_hour'];

export type SelfTalkResult = typeof SelfTalkResultSchema.Type;

export type SelfTalkFix = SelfTalkResult['fixes'][number];

export type SayItPrompt = typeof SayItPromptSchema.Type;

export type SayItCheck = typeof SayItCheckSchema.Type;

export type SayItInput = 'spoken' | 'typed';

export type CheckInFailure = IpcError | IpcDecodeError;

export type OpenRequest = { readonly path: string; readonly id: number };
