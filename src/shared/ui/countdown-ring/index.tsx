import { countdownRing } from './styles';

type Props = {
  label: string;
  value: number;
  max: number;
  text: string;
  className?: string;
};

const RADIUS = 33;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;

export function CountdownRing({ label, value, max, text, className }: Props) {
  const { root, svg, track, arc, label: labelClass } = countdownRing();
  const share = max > 0 ? Math.min(1, Math.max(0, value / max)) : 0;
  return (
    <div aria-label={label} className={root({ className })} role="timer">
      <svg aria-hidden="true" className={svg()} viewBox="0 0 76 76">
        <circle className={track()} cx="38" cy="38" fill="none" r={RADIUS} strokeWidth="6" />
        <circle
          className={arc()}
          cx="38"
          cy="38"
          fill="none"
          r={RADIUS}
          strokeDasharray={CIRCUMFERENCE}
          strokeDashoffset={CIRCUMFERENCE * (1 - share)}
          strokeLinecap="round"
          strokeWidth="6"
        />
      </svg>
      <span aria-hidden="true" className={labelClass()}>
        {text}
      </span>
    </div>
  );
}
