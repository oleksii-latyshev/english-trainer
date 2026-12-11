import type { CoachingFailure, TurnCoaching, TurnFeedback } from '../../types';

export type ReviewView =
  | { readonly tag: 'pending' }
  | { readonly tag: 'paused' }
  | { readonly tag: 'failed'; readonly reason: CoachingFailure }
  | { readonly tag: 'ready'; readonly feedback: TurnFeedback };

export function reviewView(coaching: TurnCoaching | undefined): ReviewView {
  switch (coaching?.state) {
    case undefined:
      return { tag: 'failed', reason: 'other' };
    case 'failed':
      return { tag: 'failed', reason: coaching.reason };
    case 'pending':
      return { tag: 'pending' };
    case 'paused':
      return { tag: 'paused' };
    case 'ready':
      return { tag: 'ready', feedback: coaching.feedback };
  }
}
