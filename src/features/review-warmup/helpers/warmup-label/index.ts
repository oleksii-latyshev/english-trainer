export function warmupLabel(dueCount: number): string {
  if (dueCount <= 1) return 'Warm up with 1 due phrase first';
  return `Warm up with ${dueCount} due phrases first`;
}
