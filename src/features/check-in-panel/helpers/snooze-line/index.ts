function twoDigits(value: number): string {
  return String(value).padStart(2, '0');
}

export function snoozeLine(untilMs: number): string {
  const until = new Date(untilMs);
  return `Snoozed until ${twoDigits(until.getHours())}:${twoDigits(until.getMinutes())}`;
}
