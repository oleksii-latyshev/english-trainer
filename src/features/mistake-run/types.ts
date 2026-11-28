import type { CaptureView } from '@/core/answer-capture';

export type ExercisePhase = 'open' | 'passed' | 'missed' | 'checking' | 'check-failed';

export type SpokenTarget = { readonly runId: number; readonly position: number };

export type SpokenView = CaptureView | { readonly tag: 'busy' };
