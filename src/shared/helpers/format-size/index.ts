export function formatSize(bytes: number): string {
  const megabytes = bytes / (1024 * 1024);
  if (megabytes >= 1000) return `${(megabytes / 1024).toFixed(1)} GB`;
  return `${Math.max(1, Math.round(megabytes))} MB`;
}
