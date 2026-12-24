import type { CardKind, SayItCheck, SayItInput, SayItPrompt, SelfTalkFix } from '@/core/check-in';

export type PanelView = 'home' | 'talk' | 'self-talk' | 'due' | 'focus' | 'say-it';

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

export type SayItState =
  | { readonly tag: 'loading' }
  | { readonly tag: 'none' }
  | { readonly tag: 'failed'; readonly message: string }
  | { readonly tag: 'asking'; readonly prompt: SayItPrompt; readonly error: string }
  | {
      readonly tag: 'checking';
      readonly prompt: SayItPrompt;
      readonly answer: string;
      readonly input: SayItInput;
    }
  | { readonly tag: 'done'; readonly prompt: SayItPrompt; readonly check: SayItCheck };

export type CardLeave = 'later' | 'busy' | 'done' | 'ignored';

export type CardState =
  | { readonly tag: 'hidden' }
  | { readonly tag: 'open'; readonly kind: CardKind }
  | {
      readonly tag: 'folded';
      readonly kind: CardKind;
      readonly leave: Extract<CardLeave, 'later' | 'busy'>;
      readonly until: string;
    };
