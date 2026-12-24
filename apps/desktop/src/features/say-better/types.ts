import type { CaptureView } from '@/core/answer-capture';

export type SpokenView = CaptureView | { readonly tag: 'busy' };
