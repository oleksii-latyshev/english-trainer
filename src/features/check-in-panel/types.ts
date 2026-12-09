import type { SelfTalkFix } from '@/core/check-in';

export type PanelView = 'home' | 'talk' | 'construction' | 'self-talk' | 'due' | 'focus';

export type TalkKind = 'talk' | 'focus';

export type Bubble = {
  readonly id: number;
  readonly from: 'eva' | 'you';
  readonly text: string;
};

export type SelfTalkState =
  | { readonly tag: 'speaking' }
  | { readonly tag: 'finding'; readonly transcript: string }
  | { readonly tag: 'done'; readonly transcript: string; readonly fixes: readonly SelfTalkFix[] }
  | { readonly tag: 'failed'; readonly transcript: string; readonly message: string };

export type ConstructionOutcome = {
  readonly sentence: string;
  readonly used: boolean;
};
