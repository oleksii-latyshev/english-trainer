function twoDigits(value: number): string {
  return String(value).padStart(2, '0');
}

export function timeOfDay(epochMs: number): string {
  const moment = new Date(epochMs);
  return `${twoDigits(moment.getHours())}:${twoDigits(moment.getMinutes())}`;
}

export function timeOfMinute(minuteOfDay: number): string {
  return `${twoDigits(Math.floor(minuteOfDay / 60))}:${twoDigits(minuteOfDay % 60)}`;
}

export function hourLabel(hour: number): string {
  return `Phrase of the hour · ${twoDigits(hour)}:00`;
}
