import type {
  DailyPhrasesViewSchema,
  InputKindSchema,
  IpcDecodeError,
  IpcError,
  PhraseDrillAnsweredSchema,
  PhraseDrillViewSchema,
  PhraseTranslationSchema,
  TodayPhraseSchema,
} from '@/core/ipc';

export type PhraseDrillFailure = IpcError | IpcDecodeError;

export type PhraseDrillView = typeof PhraseDrillViewSchema.Type;

export type PhraseDrillItem = PhraseDrillView['items'][number];

export type PhraseDrillAnswered = typeof PhraseDrillAnsweredSchema.Type;

export type PhraseTranslation = typeof PhraseTranslationSchema.Type;

export type DrillItemRef = { readonly sessionId: number; readonly item: number };

export type DrillStep = NonNullable<PhraseDrillView['next']>['step'];

export type DrillNext = NonNullable<PhraseDrillView['next']>;

export type DrillAnswer = {
  readonly sessionId: number;
  readonly item: number;
  readonly step: DrillStep;
  readonly tryNumber: number;
  readonly answer: string;
};

export type DailyPhrasesView = typeof DailyPhrasesViewSchema.Type;

export type PhraseCard = DailyPhrasesView['entries'][number];

export type EarlierPhrase = DailyPhrasesView['earlier'][number];

export type PhraseMaterial = PhraseCard['material'];

export type PhraseSource = PhraseMaterial['source'];

export type NextPhraseStep = NonNullable<DailyPhrasesView['next']>;

export type PhraseStage = NextPhraseStep['stage'];

export type TodayPhrase = typeof TodayPhraseSchema.Type;

type PhraseInput = typeof InputKindSchema.Type;

export type PhraseAnswer = {
  readonly position: number;
  readonly stage: PhraseStage;
  readonly answer: string | null;
  readonly input: PhraseInput;
};

export type EarlierAnswer = {
  readonly position: number;
  readonly answer: string | null;
  readonly input: PhraseInput;
};
