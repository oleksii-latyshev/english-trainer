import type { VoiceModelProgress } from '@/core/ipc';
import { formatSize } from '@/shared/helpers/format-size';

export const VOICE_DOWNLOAD_FAILED = "Eva's natural voice could not be downloaded. Try again.";

export function voiceDownloadTitle(sizeBytes: number): string {
  return `Download Eva's natural voice (~${formatSize(sizeBytes)})`;
}

export function voiceDownloadProgressText(progress: VoiceModelProgress | undefined): string {
  if (!progress || progress.downloaded_bytes === 0) return 'Starting the download…';
  return `${formatSize(progress.downloaded_bytes)} of ${formatSize(progress.total_bytes)}`;
}
