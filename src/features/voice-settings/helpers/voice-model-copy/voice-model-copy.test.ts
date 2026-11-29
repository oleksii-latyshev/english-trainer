import { describe, expect, it } from 'bun:test';
import { voiceDownloadProgressText, voiceDownloadTitle } from './index';

describe('voice model copy', () => {
  it('names the download with its size', () => {
    expect(voiceDownloadTitle(128_774_318)).toBe("Download Eva's natural voice (~123 MB)");
  });

  it('says the download is starting until bytes arrive, then shows the progress', () => {
    expect(voiceDownloadProgressText(undefined)).toBe('Starting the download…');
    expect(voiceDownloadProgressText({ downloaded_bytes: 0, total_bytes: 100 })).toBe(
      'Starting the download…',
    );
    expect(
      voiceDownloadProgressText({
        downloaded_bytes: 50 * 1024 * 1024,
        total_bytes: 123 * 1024 * 1024,
      }),
    ).toBe('50 MB of 123 MB');
  });
});
