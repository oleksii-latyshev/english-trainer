const MONTHS = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'May',
  'Jun',
  'Jul',
  'Aug',
  'Sep',
  'Oct',
  'Nov',
  'Dec',
] as const;

export type Latest = { value: number; weekIndex: number };

export function shortDate(isoDate: string): string {
  const [, month, day] = isoDate.split('-');
  const name = MONTHS[Number(month) - 1];
  if (name === undefined || day === undefined) return isoDate;
  return `${Number(day)} ${name}`;
}

export function latestValue(series: readonly (number | null)[]): Latest | null {
  for (let weekIndex = series.length - 1; weekIndex >= 0; weekIndex -= 1) {
    const value = series[weekIndex];
    if (value !== null && value !== undefined) return { value, weekIndex };
  }
  return null;
}

export function hasAnyWeek(series: readonly (number | null)[]): boolean {
  return series.some((value) => value !== null);
}

export function formatRate(value: number): string {
  return Number.isInteger(value) ? String(value) : value.toFixed(1);
}

export function whichWeek(latest: Latest, weekStarts: readonly string[]): string {
  if (latest.weekIndex === weekStarts.length - 1) return 'This week';
  const start = weekStarts[latest.weekIndex];
  return start === undefined ? 'Earlier' : `Week of ${shortDate(start)}`;
}

export function plural(count: number, one: string, many: string): string {
  return count === 1 ? one : many;
}

export function rangeNote(weekStarts: readonly string[]): string {
  const first = weekStarts[0];
  const last = weekStarts[weekStarts.length - 1];
  if (first === undefined || last === undefined) return '';
  return `Weeks of ${shortDate(first)} to ${shortDate(last)}. Weeks without a conversation stay empty.`;
}
