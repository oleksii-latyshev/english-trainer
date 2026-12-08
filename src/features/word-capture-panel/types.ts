export type Part<A> =
  | { readonly tag: 'pending' }
  | { readonly tag: 'ready'; readonly value: A }
  | { readonly tag: 'failed'; readonly message: string };

export type Explained = { readonly meaning: string; readonly example: string | undefined };

export type Lookup =
  | { readonly tag: 'empty' }
  | {
      readonly tag: 'looked-up';
      readonly text: string;
      readonly translation: Part<{ readonly language: string; readonly text: string }>;
      readonly explanation: Part<Explained>;
    };

export type SaveState =
  | { readonly tag: 'idle' }
  | { readonly tag: 'saving' }
  | { readonly tag: 'saved'; readonly alreadySaved: boolean }
  | { readonly tag: 'failed'; readonly message: string };
