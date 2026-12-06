export type PanelView = 'home' | 'talk' | 'construction' | 'due' | 'focus';

export type TalkKind = 'talk' | 'focus';

export type Bubble = {
  readonly id: number;
  readonly from: 'eva' | 'you';
  readonly text: string;
};

export type ConstructionOutcome = {
  readonly sentence: string;
  readonly used: boolean;
};
