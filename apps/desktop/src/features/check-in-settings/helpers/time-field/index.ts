const MINUTES_PER_HOUR = 60;
const MINUTES_PER_DAY = 24 * MINUTES_PER_HOUR;
const TIME_FIELD = /^(\d{2}):(\d{2})$/;

function twoDigits(value: number): string {
  return String(value).padStart(2, '0');
}

export function minutesToTime(minutes: number): string {
  const hours = Math.floor(minutes / MINUTES_PER_HOUR);
  return `${twoDigits(hours)}:${twoDigits(minutes % MINUTES_PER_HOUR)}`;
}

export function timeToMinutes(time: string): number | undefined {
  const match = TIME_FIELD.exec(time);
  if (match === null) return undefined;
  const minutes = Number(match[1]) * MINUTES_PER_HOUR + Number(match[2]);
  return Number(match[2]) < MINUTES_PER_HOUR && minutes < MINUTES_PER_DAY ? minutes : undefined;
}
