import { describe, expect, it } from 'bun:test';
import type { CaptureState } from '../../types';
import { capturedTranscript, captureView } from '.';

const listening = {
  elapsedMs: 0,
  level: 0,
  mode: 'manual',
  held: false,
  heardSpeech: false,
  liveText: 'hello',
} as const;

describe('captureView', () => {
  it('shows the live text while recording or stopping', () => {
    const recording: CaptureState = { tag: 'recording', ...listening };
    const stopping: CaptureState = { tag: 'stopping', ...listening };
    expect(captureView(recording)).toEqual({ tag: 'recording', liveText: 'hello' });
    expect(captureView(stopping)).toEqual({ tag: 'recording', liveText: 'hello' });
  });

  it('treats a transcript as being saved and trims its text', () => {
    const transcript: CaptureState = {
      tag: 'transcript',
      text: '  I did it  ',
      durationMs: 1,
      speechStoppedAtMs: 1,
    };
    expect(captureView(transcript)).toEqual({ tag: 'saving' });
    expect(capturedTranscript(transcript)).toBe('I did it');
    expect(capturedTranscript({ tag: 'idle' })).toBe('');
  });

  it('reports a failure and whether transcription can be retried', () => {
    const error: CaptureState = { tag: 'error', message: 'No microphone.' };
    expect(captureView(error)).toEqual({
      tag: 'failed',
      message: 'No microphone.',
      canRetryTranscription: false,
    });
  });
});
