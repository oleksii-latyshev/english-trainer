import { layoutSparkline, SPARKLINE_HEIGHT, SPARKLINE_WIDTH } from './geometry';
import { sparkline } from './styles';

type Props = {
  values: readonly (number | null)[];
  label: string;
  className?: string;
};

export function Sparkline({ values, label, className }: Props) {
  const styles = sparkline();
  const { slots, runs } = layoutSparkline(values);
  return (
    <svg
      aria-label={label}
      className={styles.root({ className })}
      role="img"
      viewBox={`0 0 ${SPARKLINE_WIDTH} ${SPARKLINE_HEIGHT}`}
    >
      {slots.map((slot) =>
        slot.point === null ? (
          <circle
            className={styles.gap()}
            cx={slot.x}
            cy={SPARKLINE_HEIGHT / 2}
            data-gap="true"
            key={slot.x}
            r={1.5}
          />
        ) : null,
      )}
      {runs
        .filter((run) => run.length > 1)
        .map((run) => (
          <polyline
            className={styles.line()}
            key={`${run[0]?.x}`}
            points={run.map((point) => `${point.x},${point.y}`).join(' ')}
            strokeLinecap="round"
            strokeLinejoin="round"
            strokeWidth={2}
          />
        ))}
      {slots.map((slot) =>
        slot.point === null ? null : (
          <circle
            className={styles.point()}
            cx={slot.point.x}
            cy={slot.point.y}
            data-point="true"
            key={slot.x}
            r={2.5}
          />
        ),
      )}
    </svg>
  );
}
