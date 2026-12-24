import type { SpeakingActivitySchema } from '@/core/ipc';

type SpeakingDay = (typeof SpeakingActivitySchema.Type)['days'][number];

const MAX_WEEKS = 26;
const MIN_WEEKS = 8;
const CELL_PX = 18;
const CELL_GAP_PX = 4;
const DAYS_IN_WEEK = 7;
const LEVEL_LIMITS = [0, 5, 10, 20] as const;
export const WEEKDAY_ROWS = [
  { id: 'mon', label: 'Mon' },
  { id: 'tue', label: '' },
  { id: 'wed', label: 'Wed' },
  { id: 'thu', label: '' },
  { id: 'fri', label: 'Fri' },
  { id: 'sat', label: '' },
  { id: 'sun', label: 'Sun' },
] as const;
const RECENT_DAYS = 30;

export type HeatLevel = 0 | 1 | 2 | 3 | 4;

type GridCell = {
  readonly date: string;
  readonly minutes: number;
  readonly level: HeatLevel;
  readonly isToday: boolean;
  readonly isUpcoming: boolean;
  readonly label: string;
};

type GridWeek = { readonly monthLabel: string; readonly cells: readonly GridCell[] };

export type ActivityGrid = {
  readonly weekCount: number;
  readonly weeks: readonly GridWeek[];
  readonly totalMinutes: number;
  readonly spokenDays: number;
  readonly thisWeekMinutes: number;
  readonly thisWeekSpokenDays: number;
};

function pad(value: number): string {
  return String(value).padStart(2, '0');
}

function dateKey(date: Date): string {
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

function addDays(date: Date, days: number): Date {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate() + days);
}

function mondayOf(date: Date): Date {
  const sinceMonday = (date.getDay() + DAYS_IN_WEEK - 1) % DAYS_IN_WEEK;
  return addDays(date, -sinceMonday);
}

export function heatLevel(minutes: number): HeatLevel {
  if (minutes <= LEVEL_LIMITS[0]) return 0;
  if (minutes <= LEVEL_LIMITS[1]) return 1;
  if (minutes <= LEVEL_LIMITS[2]) return 2;
  if (minutes <= LEVEL_LIMITS[3]) return 3;
  return 4;
}

function dayLabel(date: Date, minutes: number): string {
  const name = date.toLocaleDateString('en-US', { month: 'short', day: 'numeric' });
  return minutes > 0 ? `${name} · ${minutes} min` : name;
}

function buildCell(date: Date, today: Date, minutesByDate: ReadonlyMap<string, number>): GridCell {
  const key = dateKey(date);
  const isUpcoming = date.getTime() > today.getTime();
  const minutes = isUpcoming ? 0 : (minutesByDate.get(key) ?? 0);
  return {
    date: key,
    minutes,
    level: heatLevel(minutes),
    isToday: key === dateKey(today),
    isUpcoming,
    label: dayLabel(date, minutes),
  };
}

function sum(values: readonly number[]): number {
  return values.reduce((total, value) => total + value, 0);
}

export function weeksThatFit(widthPx: number): number {
  const fitting = Math.floor((widthPx + CELL_GAP_PX) / (CELL_PX + CELL_GAP_PX));
  return Math.min(MAX_WEEKS, Math.max(MIN_WEEKS, fitting));
}

export function buildActivityGrid(
  days: readonly SpeakingDay[],
  now: Date,
  weekCount: number = MAX_WEEKS,
): ActivityGrid {
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const minutesByDate = new Map(days.map((day) => [day.date, day.minutes]));
  const firstMonday = addDays(mondayOf(today), -(weekCount - 1) * DAYS_IN_WEEK);
  let previousMonth = -1;
  const weeks: GridWeek[] = Array.from({ length: weekCount }, (_, weekIndex) => {
    const monday = addDays(firstMonday, weekIndex * DAYS_IN_WEEK);
    const monthLabel =
      monday.getMonth() === previousMonth
        ? ''
        : monday.toLocaleDateString('en-US', { month: 'short' });
    previousMonth = monday.getMonth();
    const cells = Array.from({ length: DAYS_IN_WEEK }, (_, dayIndex) =>
      buildCell(addDays(monday, dayIndex), today, minutesByDate),
    );
    return { monthLabel, cells };
  });
  const allCells = weeks.flatMap((week) => week.cells);
  const currentWeek = weeks[weekCount - 1]?.cells ?? [];
  return {
    weekCount,
    weeks,
    totalMinutes: sum(allCells.map((cell) => cell.minutes)),
    spokenDays: allCells.filter((cell) => cell.minutes > 0).length,
    thisWeekMinutes: sum(currentWeek.map((cell) => cell.minutes)),
    thisWeekSpokenDays: currentWeek.filter((cell) => cell.minutes > 0).length,
  };
}

export function activitySummary(grid: ActivityGrid): string {
  if (grid.spokenDays === 0) {
    return 'Your speaking days will appear here after your first conversation.';
  }
  const days = grid.spokenDays === 1 ? 'day' : 'days';
  return `${grid.totalMinutes} min in the last ${grid.weekCount} weeks · ${grid.spokenDays} ${days} you spoke`;
}

export type RecentDay = {
  readonly date: string;
  readonly minutes: number;
  readonly level: HeatLevel;
};

export type RecentActivity = {
  readonly days: readonly RecentDay[];
  readonly thisWeekMinutes: number;
};

export function recentActivity(days: readonly SpeakingDay[], now: Date): RecentActivity {
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const minutesByDate = new Map(days.map((day) => [day.date, day.minutes]));
  const recent = Array.from({ length: RECENT_DAYS }, (_, index) => {
    const date = dateKey(addDays(today, index + 1 - RECENT_DAYS));
    const minutes = minutesByDate.get(date) ?? 0;
    return { date, minutes, level: heatLevel(minutes) };
  });
  return { days: recent, thisWeekMinutes: buildActivityGrid(days, now, 1).thisWeekMinutes };
}
