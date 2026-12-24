function whenLine(intervalDays: number): string {
  if (intervalDays <= 0) return 'today';
  return intervalDays === 1 ? 'in 1 day' : `in ${intervalDays} days`;
}

export function nextReviewLine(intervalDays: number): string {
  return `Next review ${whenLine(intervalDays)}, same as in Memory.`;
}
