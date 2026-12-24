import type { CaptureState } from '../../types';

export type CaptureView =
  | { readonly tag: 'idle' }
  | { readonly tag: 'requesting' }
  | { readonly tag: 'recording'; readonly liveText: string }
  | { readonly tag: 'transcribing' }
  | { readonly tag: 'saving' }
  | { readonly tag: 'failed'; readonly message: string; readonly canRetryTranscription: boolean };

export const BUSY_CAPTURE_REASON = 'Finish or cancel the other answer first.';

export function capturedTranscript(capture: CaptureState): string {
  return capture.tag === 'transcript' ? capture.text.trim() : '';
}

function problemOf(capture: CaptureState): string {
  if (capture.tag === 'error') return capture.failure?.message ?? capture.message;
  if (capture.tag === 'ready') return capture.failure?.message ?? '';
  return '';
}

export function captureView(capture: CaptureState): CaptureView {
  switch (capture.tag) {
    case 'idle':
      return { tag: 'idle' };
    case 'requesting':
      return { tag: 'requesting' };
    case 'recording':
    case 'stopping':
      return { tag: 'recording', liveText: capture.liveText };
    case 'transcribing':
      return { tag: 'transcribing' };
    case 'transcript':
      return { tag: 'saving' };
    case 'ready':
      return { tag: 'failed', message: problemOf(capture), canRetryTranscription: true };
    case 'error':
      return { tag: 'failed', message: problemOf(capture), canRetryTranscription: false };
  }
}

export function heldLiveText(capture: CaptureState, shown: string): string {
  switch (capture.tag) {
    case 'recording':
      return capture.liveText;
    case 'stopping':
    case 'transcribing':
    case 'transcript':
      return shown;
    case 'idle':
    case 'requesting':
    case 'ready':
    case 'error':
      return '';
  }
}
