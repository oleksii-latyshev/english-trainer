export const SPARKLINE_WIDTH = 160;
export const SPARKLINE_HEIGHT = 40;
const PADDING = 4;

type SparklinePoint = { x: number; y: number };

export type SparklineLayout = {
  slots: readonly { x: number; point: SparklinePoint | null }[];
  runs: readonly (readonly SparklinePoint[])[];
};

function xOf(index: number, count: number): number {
  if (count <= 1) return SPARKLINE_WIDTH / 2;
  return PADDING + (index * (SPARKLINE_WIDTH - 2 * PADDING)) / (count - 1);
}

function yOf(value: number, max: number): number {
  const usable = SPARKLINE_HEIGHT - 2 * PADDING;
  if (max <= 0) return SPARKLINE_HEIGHT - PADDING;
  return SPARKLINE_HEIGHT - PADDING - (value / max) * usable;
}

export function layoutSparkline(values: readonly (number | null)[]): SparklineLayout {
  const max = Math.max(0, ...values.filter((value): value is number => value !== null));
  const slots = values.map((value, index) => ({
    x: xOf(index, values.length),
    point: value === null ? null : { x: xOf(index, values.length), y: yOf(value, max) },
  }));
  const runs: SparklinePoint[][] = [];
  let current: SparklinePoint[] = [];
  for (const slot of slots) {
    if (slot.point === null) {
      if (current.length > 0) runs.push(current);
      current = [];
    } else {
      current.push(slot.point);
    }
  }
  if (current.length > 0) runs.push(current);
  return { slots, runs };
}
